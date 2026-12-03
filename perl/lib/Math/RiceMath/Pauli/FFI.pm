package Math::RiceMath::Pauli::FFI;
use 5.020;
use strict;
use warnings;
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::Pauli::Error;

sub initialize_records {
    require FFI::Platypus::Record;
    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records stay in the authorized internal module.
    {

        package Math::RiceMath::Pauli::FFI::String;
        FFI::Platypus::Record::record_layout_1(qw(size_t n opaque x opaque z uint32 phase));
    }
    {

        package Math::RiceMath::Pauli::FFI::Tableau;
        FFI::Platypus::Record::record_layout_1(qw(size_t n opaque bits opaque signs));
    }
    {

        package Math::RiceMath::Pauli::FFI::Detail;
        FFI::Platypus::Record::record_layout_1(
            qw(sint32 code uint32 set uint64 expected uint64 found uint64 index double expected_value double found_value string(32) field string(128) reason)
        );
    }
    return;
}
my ( $ffi, $kind_name );
my %functions;
my $root = dirname(
    dirname( dirname( dirname( dirname( dirname( File::Spec->rel2abs(__FILE__) ) ) ) ) ) );

sub initialize {
    return if $ffi;
    my $default = File::Spec->catfile( $root, 'target', 'release',
        'libricemath_pauli_capi' . ( $^O eq 'darwin' ? '.dylib' : '.so' ) );
    my $path = $ENV{RICEMATH_PAULI_LIB} // $default;
    -f $path
        or Math::RiceMath::Pauli::Error::LibraryNotFound->throw( message =>
            "C library not found: RICEMATH_PAULI_LIB ($path); repository default ($default)" );
    require FFI::Platypus;
    require FFI::Platypus::Buffer;
    initialize_records();
    $ffi = FFI::Platypus->new( api => 2, lib => $path );
    $ffi->type( 'record(Math::RiceMath::Pauli::FFI::String)*'  => 'P' );
    $ffi->type( 'record(Math::RiceMath::Pauli::FFI::Tableau)*' => 'T' );
    $ffi->type( 'record(Math::RiceMath::Pauli::FFI::Detail)*'  => 'D' );
    $kind_name = $ffi->function( 'rm_pauli_error_kind_name', ['sint32'], 'string' );
    return;
}

sub buffer {
    my ( $a, $format, $buffers ) = @_;
    push @{$buffers}, [ $a, pack( $format, @{$a} ), $format ];
    return FFI::Platypus::Buffer::scalar_to_pointer( $buffers->[-1][1] );
}

sub marshal_record {
    my ( $h, $type, $buffers, $records, $parse ) = @_;
    my @fields = $type eq 'P' ? qw(x z) : qw(bits signs);
    my $n      = $h->{n};
    my $w      = int( ( $n + 63 ) / 64 );
    my @sizes  = $type eq 'P' ? ( $w, $w ) : ( 4 * $n * $w, int( ( 2 * $n + 63 ) / 64 ) );
    my %values = ( n => $n );
    $values{phase} = $h->{phase} // 0 if $type eq 'P';
    for my $i ( 0 .. 1 ) {
        my $a = $h->{ $fields[$i] };
        if ( !$parse && @{$a} != $sizes[$i] ) {
            my $d = Math::RiceMath::Pauli::FFI::Detail->new(
                code     => 2,
                set      => 3,
                expected => $sizes[$i],
                found    => scalar @{$a},
                field    => $fields[$i]
            );
            Math::RiceMath::Pauli::Error->from_detail( $d, 'size_mismatch' );
        }
        $values{ $fields[$i] } = buffer( $a, 'Q*', $buffers );
    }
    my $class = __PACKAGE__ . ( $type eq 'P' ? '::String' : '::Tableau' );
    my $r     = $class->new(%values);
    push @{$records}, [ $h, $r, $type ];
    return $r;
}

sub rng_closure {
    my ( $cb, $failure ) = @_;
    return $ffi->closure(
        sub {
            return 0 if $failure->{failed};
            my $v;
            local $@ = undef;
            my $ok = eval { $v = $cb->(); 1 };
            if ( !$ok ) { @{$failure}{qw(failed exception)} = ( 1, $@ ); }
            return $failure->{failed} ? 0 : $v;
        }
    );
}

sub sync_records {
    my ($records) = @_;
    for my $r ( @{$records} ) {
        $r->[0]{n}     = $r->[1]->n;
        $r->[0]{phase} = $r->[1]->phase if $r->[2] eq 'P';
    }
    return;
}

sub invoke {
    my ( $row, @args ) = @_;
    initialize();
    my ( $name, $c_name, $names, $types, $result ) = @{$row};
    my ( @c, @ct, @buffers, @records );
    my $failure = {};
    my ( $out, $value, $count ) = ( undef, 0, 0 );
    my $writer = $args[1];
    my ($return_hash) = grep { ref $_ eq 'HASH' } reverse @args;

    if ( $name eq 'parse_tableau' ) {
        my ( $s, $bits, $signs ) = @args;
        $out  = { n => 0, bits => $bits, signs => $signs };
        @args = ( $s, length($s), $out, scalar @{$bits}, scalar @{$signs} );
    }
    if ( $name eq 'write_tableau' ) {
        $out  = "\0" x ( 2 * $args[0]{n} * ( $args[0]{n} + 2 ) );
        @args = ( $args[0], FFI::Platypus::Buffer::scalar_to_pointer($out), length($out) );
    }
    for my $type ( split /[ ]/x, $types ) {
        my $arg = shift @args;
        $arg = marshal_record( $arg, $type, \@buffers, \@records, $name eq 'parse_tableau' )
            if $type eq 'P' || $type eq 'T';
        if ( $type eq 'A' ) {
            push @c,  buffer( $arg, 'Q*', \@buffers ), scalar @{$arg};
            push @ct, 'opaque',                        'size_t';
            next;
        }
        if ( $type eq 'R' ) {
            push @c,  rng_closure( $arg, $failure ), undef;
            push @ct, '(opaque)->uint64',            'opaque';
            next;
        }
        push @c,  $arg;
        push @ct, $type;
    }
    my $size = $ffi->sizeof('size_t');
    if ( $result eq 'support' ) {
        $out = "\0" x ( $c[0]->n * $size );
        push @c,  FFI::Platypus::Buffer::scalar_to_pointer($out), $c[0]->n, \$count;
        push @ct, 'opaque',                                       'size_t', 'size_t*';
    }
    elsif ( $result =~ /\A(?:size_t|uint8|sint32)\z/x ) { push @c, \$value; push @ct, "$result*"; }
    my $d      = Math::RiceMath::Pauli::FFI::Detail->new;
    my $fn     = $functions{$name} //= $ffi->function( $c_name, [ @ct, 'D' ], 'sint32' );
    my $status = $fn->call( @c, $d );
    @{ $_->[0] } = unpack( $_->[2], $_->[1] ) for @buffers;
    sync_records( \@records );
    ## no critic (ErrorHandling::RequireCarping) -- Preserve the original callback exception.
    die $failure->{exception} if $failure->{failed};
    Math::RiceMath::Pauli::Error->from_detail( $d, $kind_name->call($status) ) if $status;
    return [ unpack( $size == 8 ? 'Q*' : 'L*', substr( $out, 0, $count * $size ) ) ]
        if $result eq 'support';
    return $out if $result eq 'parse';
    $value = substr( $out, 0, $value ) if $name eq 'write_tableau';
    ${$writer} = $value if $name eq 'write_tableau' && defined $writer;
    return $return_hash if $result eq 'mutate';
    return $value;
}
1;
__END__
=head1 NAME

Math::RiceMath::Pauli::FFI - Internal FFI support

=cut
