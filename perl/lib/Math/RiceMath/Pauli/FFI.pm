package Math::RiceMath::Pauli::FFI;
use 5.020;
use strict;
use warnings;
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::Pauli::Error;

## no critic (Modules::ProhibitMultiplePackages) -- ABI records stay in the authorized internal module.
my ( $ffi, $kind_name );
my %functions;
my $root = dirname(
    dirname( dirname( dirname( dirname( dirname( File::Spec->rel2abs(__FILE__) ) ) ) ) ) );

my $releases = 'https://github.com/ricemath/ricemath-pauli/releases';

sub library_names {
    my ($os) = @_;
    $os //= $^O;
    return qw(ricemath_pauli_capi.dll libricemath_pauli_capi.dll) if $os eq 'MSWin32';
    return ('libricemath_pauli_capi.dylib')                       if $os eq 'darwin';
    return ('libricemath_pauli_capi.so');
}

sub first_in_dirs {
    my ( $dirs, $names ) = @_;
    for my $dir ( grep { defined && length } @{$dirs} ) {
        for my $name ( @{$names} ) {
            my $file = File::Spec->catfile( $dir, $name );
            return $file if -f $file;
        }
    }
    return;
}

sub alien_library {
    my ($names) = @_;
    my %wanted  = map { $_ => 1 } @{$names};
    my @files   = eval {
        require Alien::RiceMath;
        my @list;
        if ( Alien::RiceMath->can('library_for') ) {
            push @list, Alien::RiceMath->library_for('ricemath_pauli_capi');
        }
        if ( !grep { defined && length } @list ) {
            @list = Alien::RiceMath->dynamic_libs;
        }
        @list;
    };
    my ($hit)
        = grep { defined && length && $wanted{ ( File::Spec->splitpath($_) )[2] } && -f $_ } @files;
    return $hit;
}

sub find_library {
    my ($os) = @_;
    $os //= $^O;
    my @names = library_names($os);
    my $env   = $ENV{RICEMATH_PAULI_LIB};
    if ( defined $env && length $env ) {
        return $env if -f $env;
        Math::RiceMath::Pauli::Error::LibraryNotFound->throw( message =>
                "C library not found: RICEMATH_PAULI_LIB is set to a missing path ($env); expected $names[0]; prebuilt archives: $releases"
        );
    }
    my $found = alien_library( \@names );
    return $found if defined $found;
    my @share = map { File::Spec->catdir( $_, 'auto', 'share', 'dist', 'Math-RiceMath-Pauli' ) }
        grep { !ref } @INC;
    my $sep      = $os eq 'MSWin32' ? q{;} : q{:};
    my @env_dirs = map { split /\Q$sep\E/x, $_ }
        grep { defined && length } @ENV{ 'LD_LIBRARY_PATH', 'DYLD_LIBRARY_PATH' },
        ( $os eq 'MSWin32' ? $ENV{PATH} : () );
    my $check
        = eval { require FFI::CheckLib; FFI::CheckLib::find_lib( lib => 'ricemath_pauli_capi' ) };
    $found = first_in_dirs( \@share, \@names ) // ( $check && -f $check ? $check : undef )
        // first_in_dirs( [ @env_dirs, qw(/usr/local/lib /usr/lib /opt/homebrew/lib) ], \@names )
        // first_in_dirs( [ File::Spec->catdir( $root, 'target', 'release' ) ],         \@names );
    return $found if defined $found;
    Math::RiceMath::Pauli::Error::LibraryNotFound->throw( message =>
            "C library not found: set RICEMATH_PAULI_LIB to $names[0] or install it; prebuilt archives: $releases"
    );
    return;
}

sub initialize {
    return if $ffi;
    my $path = find_library();
    require FFI::Platypus;
    require FFI::Platypus::Buffer;
    {
        require FFI::Platypus::Record;

        package Math::RiceMath::Pauli::FFI::String;
        FFI::Platypus::Record::record_layout_1(qw(size_t n opaque x opaque z uint32 phase));

        package Math::RiceMath::Pauli::FFI::Tableau;
        FFI::Platypus::Record::record_layout_1(qw(size_t n opaque bits opaque signs));

        package Math::RiceMath::Pauli::FFI::Gate;
        FFI::Platypus::Record::record_layout_1(qw(sint32 kind size_t a size_t b));

        package Math::RiceMath::Pauli::FFI::Detail;
        FFI::Platypus::Record::record_layout_1(
            qw(sint32 code uint32 set uint64 expected uint64 found uint64 index double expected_value double found_value string(32) field string(128) reason)
        );
    }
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

sub gate_buffer {
    my ( $gates, $buffers, $write ) = @_;
    my $bytes = q{};
    for my $entry ( @{$gates} ) {
        my $g = $entry // {};
        my $r = Math::RiceMath::Pauli::FFI::Gate->new(
            kind => $g->{kind} // 0,
            a    => $g->{a}    // 0,
            b    => $g->{b}    // 0
        );
        $bytes .= ${$r};
    }
    push @{$buffers}, [ $gates, $bytes, $write ];
    return FFI::Platypus::Buffer::scalar_to_pointer( $buffers->[-1][1] );
}

sub sync_gates {
    my ($buffers) = @_;
    for my $entry ( @{$buffers} ) {
        my ( $gates, $bytes, $write ) = @{$entry};
        next if !$write;
        my $r    = Math::RiceMath::Pauli::FFI::Gate->new;
        my $size = length ${$r};
        for my $i ( 0 .. $#{$gates} ) {
            ${$r} = substr( $bytes, $i * $size, $size );
            $gates->[$i] = { kind => $r->kind, a => $r->a, b => $r->b };
        }
    }
    return;
}

sub text_args {
    my ( $name, $args ) = @_;
    if ( $name =~ /\Aparse_pauli/x ) {
        my ( $s, @rest ) = @{$args};
        my $n = $name eq 'parse_pauli_sparse' ? shift @rest : 0;
        my ( $x, $z ) = @rest;
        if ( @{$x} != @{$z} ) {
            my $d = Math::RiceMath::Pauli::FFI::Detail->new(
                code     => 2,
                set      => 3,
                expected => scalar @{$x},
                found    => scalar @{$z},
                field    => 'z'
            );
            Math::RiceMath::Pauli::Error->from_detail( $d, 'size_mismatch' );
        }
        my $p = { n => $n, x => $x, z => $z, phase => 0 };
        @{$args}
            = ( $s, length($s), ( $name eq 'parse_pauli_sparse' ? ($n) : () ), $p, scalar @{$x} );
        return $p;
    }
    if ( $name eq 'parse_tableau' ) {
        my ( $s, $bits, $signs ) = @{$args};
        my $t = { n => 0, bits => $bits, signs => $signs };
        @{$args} = ( $s, length($s), $t, scalar @{$bits}, scalar @{$signs} );
        return $t;
    }
    if ( $name =~ /\Awrite_/x ) {
        my $n        = $args->[0]{n};
        my $capacity = $name eq 'write_tableau' ? 2 * $n * ( $n + 2 ) : $n + 3;
        $capacity = $n * ( length($n) + 2 ) + 4 if $name eq 'write_pauli_sparse';
        my $bytes = "\0" x $capacity;
        @{$args} = ( $args->[0], FFI::Platypus::Buffer::scalar_to_pointer($bytes), $capacity );
        return \$bytes;
    }
    return;
}

sub marshal_args {
    my ( $types,   $args,    $parse,        $storage ) = @_;
    my ( $buffers, $records, $gate_buffers, $failure ) = @{$storage};
    my ( @c,       @ct );
    for my $type ( split /[ ]/x, $types ) {
        my $arg = shift @{$args};
        $arg = marshal_record( $arg, $type, $buffers, $records, $parse )
            if $type eq 'P' || $type eq 'T';
        if ( $type eq 'G' || $type eq 'L' || $type eq 'B' ) {
            my $g = $type eq 'G' ? [$arg] : $arg;
            push @c,  gate_buffer( $g, $gate_buffers, $type eq 'B' );
            push @ct, 'opaque';
            if ( $type ne 'G' ) { push @c, scalar @{$g}; push @ct, 'size_t'; }
            next;
        }
        if ( $type eq 'A' ) {
            push @c,  buffer( $arg, 'Q*', $buffers ), scalar @{$arg};
            push @ct, 'opaque',                       'size_t';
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
    return ( \@c, \@ct );
}

sub count_args {
    my ( $result, $c, $ct, $out ) = @_;
    my ( $value, $count, $target ) = @{$out}{qw(value count target)};
    if ( $result eq 'measure' ) {
        push @{$c},  $value,    $count;
        push @{$ct}, 'sint32*', 'sint32*';
    }
    if ( $result eq 'count' || $result eq 'target' ) {
        push @{$c},  $count;
        push @{$ct}, 'size_t*';
    }
    if ( $result eq 'target' ) { push @{$c}, $target; push @{$ct}, 'size_t*'; }
    return;
}

sub invoke {
    my ( $row, @args ) = @_;
    initialize();
    my ( $name, $c_name, $names, $types, $result ) = @{$row};
    my ( @buffers, @records, @gate_buffers );
    my $failure = {};
    my ( $value, $count, $target ) = ( 0, 0, 0 );
    my $gate_out      = $args[-1];
    my $writer        = $args[1];
    my ($return_hash) = grep { ref $_ eq 'HASH' && exists $_->{n} } reverse @args;

    my $out = text_args( $name, \@args );
    my ( $c, $ct ) = marshal_args(
        $types, \@args,
        $result eq 'parse',
        [ \@buffers, \@records, \@gate_buffers, $failure ]
    );
    my $size = $ffi->sizeof('size_t');
    if ( $result eq 'support' ) {
        $out = "\0" x ( $c->[0]->n * $size );
        push @{$c},  FFI::Platypus::Buffer::scalar_to_pointer($out), $c->[0]->n, \$count;
        push @{$ct}, 'opaque',                                       'size_t',   'size_t*';
    }
    elsif ( $result =~ /\A(?:size_t|uint8|sint32)\z/x ) {
        push @{$c},  \$value;
        push @{$ct}, "$result*";
    }
    count_args( $result, $c, $ct, { value => \$value, count => \$count, target => \$target } );
    my $d      = Math::RiceMath::Pauli::FFI::Detail->new;
    my $fn     = $functions{$name} //= $ffi->function( $c_name, [ @{$ct}, 'D' ], 'sint32' );
    my $status = $fn->call( @{$c}, $d );
    @{ $_->[0] } = unpack( $_->[2], $_->[1] ) for @buffers;
    sync_records( \@records );
    sync_gates( \@gate_buffers );
    ## no critic (ErrorHandling::RequireCarping) -- Preserve the original callback exception.
    die $failure->{exception} if $failure->{failed};
    Math::RiceMath::Pauli::Error->from_detail( $d, $kind_name->call($status) ) if $status;
    return [ unpack( $size == 8 ? 'Q*' : 'L*', substr( $out, 0, $count * $size ) ) ]
        if $result eq 'support';
    return $out if $result eq 'parse';
    $value = substr( ${$out}, 0, $value ) if $name =~ /\Awrite_/x;
    ${$writer} = $value if $name =~ /\Awrite_/x && defined $writer;
    return $count              if $result eq 'count';
    return [ $count, $target ] if $result eq 'target';
    return [ $value, $count ]  if $result eq 'measure';
    return $gate_out           if $result eq 'gates';
    return $return_hash        if $result eq 'mutate';
    return $value;
}
1;
__END__
=head1 NAME

Math::RiceMath::Pauli::FFI - Internal FFI support

=cut
