package Math::RiceMath::Pauli::FFI;
use 5.020;
use strict;
use warnings;
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus;
use FFI::Platypus::Buffer qw(scalar_to_pointer);
use Math::RiceMath::Pauli::Error;
## no critic (Modules::ProhibitMultiplePackages) -- ABI records stay in the authorized internal module.
{

    package Math::RiceMath::Pauli::FFI::String;
    use FFI::Platypus::Record;
    record_layout_1(qw(size_t n opaque x opaque z uint32 phase));
}
{

    package Math::RiceMath::Pauli::FFI::Tableau;
    use FFI::Platypus::Record;
    record_layout_1(qw(size_t n opaque bits opaque signs));
}
{

    package Math::RiceMath::Pauli::FFI::Detail;
    use FFI::Platypus::Record;
    record_layout_1(
        qw(sint32 code uint32 set uint64 expected uint64 found uint64 index double expected_value double found_value string(32) field string(128) reason)
    );
}
my $root    = dirname( dirname( dirname( dirname( dirname( dirname(__FILE__) ) ) ) ) );
my $default = File::Spec->catfile( $root, 'target', 'release',
    'libricemath_pauli_capi' . ( $^O eq 'darwin' ? '.dylib' : '.so' ) );
my $path = $ENV{RICEMATH_PAULI_LIB} // $default;
-f $path
    or Math::RiceMath::Pauli::Error::LibraryNotFound->throw(
    message => "C library not found: RICEMATH_PAULI_LIB ($path); repository default ($default)" );
my $ffi = FFI::Platypus->new( api => 2, lib => $path );
$ffi->type( 'record(Math::RiceMath::Pauli::FFI::String)*'  => 'P' );
$ffi->type( 'record(Math::RiceMath::Pauli::FFI::Tableau)*' => 'T' );
$ffi->type( 'record(Math::RiceMath::Pauli::FFI::Detail)*'  => 'D' );
my $kind_name = $ffi->function( 'rm_pauli_error_kind_name', ['sint32'], 'string' );

END { undef $kind_name; undef $ffi; }

sub marshal_record {
    my ( $h, $type, $keep, $updates, $parse ) = @_;
    my @fields = $type eq 'P' ? qw(x z) : qw(bits signs);
    my $n      = $h->{n};
    my $w      = int( ( $n + 63 ) / 64 );
    my @sizes  = $type eq 'P' ? ( $w, $w ) : ( 4 * $n * $w, int( ( 2 * $n + 63 ) / 64 ) );
    my %values = ( n => $n );
    $values{phase} = $h->{phase} // 0 if $type eq 'P';
    for my $i ( 0 .. 1 ) {
        my $a = $h->{ $fields[$i] };
        if ( !$parse && @{$a} != $sizes[$i] ) {
            Math::RiceMath::Pauli::Error::SizeMismatch->throw(
                message   => 'storage length mismatch',
                kind      => 2,
                kind_name => 'size_mismatch',
                field     => $fields[$i],
                expected  => $sizes[$i],
                found     => scalar @{$a}
            );
        }
        push @{$keep}, pack 'Q*', @{$a};
        $values{ $fields[$i] } = scalar_to_pointer( $keep->[-1] );
        my $slot = $#{$keep};
        push @{$updates}, sub { @{$a} = unpack 'Q*', $keep->[$slot]; return; };
    }
    my $class = __PACKAGE__ . ( $type eq 'P' ? '::String' : '::Tableau' );
    my $r     = $class->new(%values);
    push @{$updates}, sub { $h->{n} = $r->n; $h->{phase} = $r->phase if $type eq 'P'; return; };
    return $r;
}

sub rng_closure {
    my ( $cb, $saved, $failed ) = @_;
    return $ffi->closure(
        sub {
            return 0 if ${$failed};
            my $v;
            local $@ = undef;
            my $ok = eval { $v = $cb->(); 1 };
            if ( !$ok ) { ${$saved} = $@; ${$failed} = 1; }
            return ${$failed} ? 0 : $v;
        }
    );
}

sub invoke {
    my ( $name, $names, $types, $result, @args ) = @_;
    my ( @c, @ct, @keep, @updates, $saved, $failed );
    my $out;
    my $writer = $args[1];
    my ($return_hash) = grep { ref $_ eq 'HASH' } reverse @args;
    $return_hash = $args[0] if $name =~ /\A(?:apply_|random_)/x;
    if ( $name eq 'parse_tableau' ) {
        my ( $s, $bits, $signs ) = @args;
        $out  = { n => 0, bits => $bits, signs => $signs };
        @args = ( $s, length($s), $out, scalar @{$bits}, scalar @{$signs} );
    }
    if ( $name eq 'write_tableau' ) {
        $out  = "\0" x ( 2 * $args[0]{n} * ( $args[0]{n} + 2 ) );
        @args = ( $args[0], scalar_to_pointer($out), length($out) );
    }
    for my $type ( split /[ ]/x, $types ) {
        my $arg = shift @args;
        if ( $type eq 'P' || $type eq 'T' ) {
            $arg = marshal_record( $arg, $type, \@keep, \@updates, $name eq 'parse_tableau' );
        }
        if ( $type eq 'A' ) {
            push @keep, pack 'Q*', @{$arg};
            my $slot = $#keep;
            push @updates, sub { @{$arg} = unpack 'Q*', $keep[$slot]; return; };
            push @c,       scalar_to_pointer( $keep[-1] ), scalar @{$arg};
            push @ct,      'opaque',                       'size_t';
            next;
        }
        if ( $type eq 'R' ) {
            my $cb = $arg;
            $arg = rng_closure( $cb, \$saved, \$failed );
            push @c,  $arg,               undef;
            push @ct, '(opaque)->uint64', 'opaque';
            next;
        }
        push @c,  $arg;
        push @ct, $type;
    }
    my ( $value, $count ) = ( 0, 0 );
    if ( $result eq 'support' ) {
        $out = "\0" x ( $c[0]->n * $ffi->sizeof('size_t') );
        push @c,  scalar_to_pointer($out), $c[0]->n, \$count;
        push @ct, 'opaque',                'size_t', 'size_t*';
    }
    elsif ( $result ne 'mutate' && $result ne 'parse' ) { push @c, \$value; push @ct, "$result*"; }
    my $d      = Math::RiceMath::Pauli::FFI::Detail->new;
    my $status = $ffi->function( "rm_pauli_$name", [ @ct, 'D' ], 'sint32' )->call( @c, $d );
    $_->() for @updates;
    ## no critic (ErrorHandling::RequireCarping) -- Preserve the exact callback exception.
    die $saved                                                                 if $failed;
    Math::RiceMath::Pauli::Error->from_detail( $d, $kind_name->call($status) ) if $status;
    return [
        unpack(
            $ffi->sizeof('size_t') == 8 ? 'Q*' : 'L*',
            substr( $out, 0, $count * $ffi->sizeof('size_t') )
        )
        ]
        if $result eq 'support';
    return $out if $result eq 'parse';

    if ( $name eq 'write_tableau' ) {
        my $text = substr( $out, 0, $value );
        ${$writer} = $text if defined $writer;
        return $text;
    }
    return $return_hash if $result eq 'mutate';
    return $value;
}
1;
__END__
=head1 NAME

Math::RiceMath::Pauli::FFI - Internal C library transport

=head1 DESCRIPTION

Loads RICEMATH_PAULI_LIB or the repository release library. Owns temporary
records, storage and closures for each call. Not a public interface.

=head1 LICENSE

MIT OR Apache-2.0. Copyright Kevin J. Rice.

=cut
