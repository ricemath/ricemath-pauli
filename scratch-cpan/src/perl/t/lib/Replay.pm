package Replay;
use 5.020;
use strict;
use warnings;
use autodie;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use Math::BigInt;
use Scalar::Util qw(blessed);
use Math::RiceMath::Pauli;

# ABI order: public sub, descriptor layout, positions of integer arguments.
my @table = map { [ split /[|]/x, $_, -1 ] } split /\n/x, <<'FUNCTIONS';
words|n|0
tableau_bits_len|n|0
tableau_signs_len|n|0
synthesis_bound|n|0
identity|!|
letter|!|
set_letter|!|
weight|p|
support|p|
product|pp|2
symplectic_inner_product|pp|
commutes|pp|
apply_h|tn|1
apply_s|tn|1
apply_s_dag|tn|1
apply_x|tn|1
apply_y|tn|1
apply_z|tn|1
apply_cx|tnn|1,2
apply_cz|tnn|1,2
apply_swap|tnn|1,2
tableau_identity|!|
is_symplectic|nw|0
tableau_row|!|
apply_gate|tg|
apply_circuit|tG|
conjugate|tp|2
compose|tt|2
inverse|t|1
random_clifford|nn|0
synthesize|t|1,2,3
parse_pauli|sn|1,2
write_pauli|p|1
parse_tableau|snn|1,2
write_tableau|t|1
apply_sqrt_x|tn|1
apply_sqrt_x_dag|tn|1
apply_sqrt_y|tn|1
apply_sqrt_y_dag|tn|1
conjugate_inverse|tp|2,3
random_pauli|nn|0
random_pauli_nonidentity|nn|0
apply_cy|tnn|1,2
apply_iswap|tnn|1,2
apply_iswap_dag|tnn|1,2
apply_sqrt_xx|tnn|1,2
invert_circuit|nG|0,2
cancel_inverse_pairs|nG|0
propagate_pauli|Gp|
propagate_pauli_back|Gp|
pauli_to_z_bound|n|0
pauli_to_z_circuit|p|1
parse_pauli_sparse|snn|1,2,3
write_pauli_sparse|p|1
parse_pauli_reversed|sn|1,2
write_pauli_reversed|p|1
apply_sqrt_xx_dag|tnn|1,2
apply_sqrt_yy|tnn|1,2
apply_sqrt_yy_dag|tnn|1,2
apply_sqrt_zz|tnn|1,2
apply_sqrt_zz_dag|tnn|1,2
FUNCTIONS
my $root = dirname( dirname( dirname( dirname( File::Spec->rel2abs(__FILE__) ) ) ) );
my @native;

sub names {
    return map { $_->[0] } @table;
}

sub words {
    my ($text) = @_;
    return [] if $text eq q{} || $text eq '-';
    my @words;
    for my $hex ( split /,/x, $text ) {
        croak 'invalid hex slot' if $hex !~ /\A[0-9a-f]{16}\z/x;
        push @words, unpack 'Q<', scalar reverse pack 'H*', $hex;
    }
    return \@words;
}

sub number_bits {
    my ( $value,   $width ) = @_;
    my ( $integer, $float ) = ( $width // 64 ) == 32 ? ( 'L<', 'f<' ) : ( 'Q<', 'd<' );
    return unpack $integer, pack $float, $value;
}

sub read_rows {
    my $path = $ENV{RICEMATH_PAULI_RESULTS}
        or croak 'RICEMATH_PAULI_RESULTS must name the generated fixture_results.tsv';
    open my $file, '<', $path;
    my @lines = <$file>;
    close $file;
    my ( @rows, $end );
    for my $line (@lines) {
        chomp $line;
        croak 'data after END' if defined $end;
        if ( $line =~ /\AEND[ ]([0-9]+)\z/x ) { $end = 0 + $1; next; }
        my @cells = split /\t/x, $line, -1;
        croak 'invalid R record' if @cells != 8 || $cells[0] ne 'R';
        my ( undef, $type, $number, $id, $args, $expected, $status, $field ) = @cells;
        croak 'invalid row type' if $type !~ /\A(?:fixture|native-random|oversized-index|probe)\z/x;
        croak 'unknown function number'        if $number !~ /\A[0-9]+\z/x || $number >= @table;
        croak 'invalid status or detail field' if $status !~ /\A[0-9]+\z/x || !$field;
        words($expected);
        push @rows,
            {
            type     => $type,
            id       => $id,
            number   => $number,
            name     => $table[$number][0],
            args     => words($args),
            expected => $expected,
            status   => 0 + $status,
            field    => $field
            };
    }
    croak 'missing END count' if !defined $end;
    return ( \@rows, $end );
}

sub read_value {
    my ( $reader, $kind, $count ) = @_;
    my $words = $reader->{words};
    if ( $kind eq 'w' ) {
        $count //= @{$words} - $reader->{at};
        croak 'BadCall' if $count > @{$words} - $reader->{at};
        my @out = @{$words}[ $reader->{at} .. $reader->{at} + $count - 1 ];
        $reader->{at} += $count;
        return \@out;
    }
    if ( $kind eq 'n' ) {
        my $raw = read_value( $reader, 'w', 1 )->[0];
        my $n   = unpack 'd<', pack 'Q<', $raw;
        croak 'BadCall' if !( $n >= 0 && $n <= 16_777_216 ) || int($n) != $n;
        return int $n;
    }
    return { map { $_ => read_value( $reader, 'n' ) } qw(kind a b) } if $kind eq 'g';
    return [ map { read_value( $reader, 'g' ) } 1 .. read_value( $reader, 'n' ) ]
        if $kind eq 'G';
    return pack 'C*', map { read_value( $reader, 'n' ) } 1 .. read_value( $reader, 'n' )
        if $kind eq 's';
    my $n = read_value( $reader, 'n' );
    my $w = int( ( $n + 63 ) / 64 );
    return {
        n     => $n,
        phase => read_value( $reader, 'n' ),
        x     => read_value( $reader, 'w', $w ),
        z     => read_value( $reader, 'w', $w )
        }
        if $kind eq 'p';
    return {
        n     => $n,
        bits  => read_value( $reader, 'w', 4 * $n * $w ),
        signs => read_value( $reader, 'w', int( ( 2 * $n + 63 ) / 64 ) )
    };
}

sub zero_pauli {
    my ($n) = @_;
    my $w = int( ( $n + 63 ) / 64 );
    return { n => $n, phase => 0, x => [ (0) x $w ], z => [ (0) x $w ] };
}

sub zero_tableau {
    my ($n) = @_;
    return {
        n     => $n,
        bits  => [ (0) x ( 4 * $n * int( ( $n + 63 ) / 64 ) ) ],
        signs => [ (0) x int( ( 2 * $n + 63 ) / 64 ) ]
    };
}

sub random_source {
    my ( $slot, $row ) = @_;
    if ( $row->{type} eq 'native-random' ) {
        if ( !@native ) {
            open my $file, '<', File::Spec->catfile( $root, 'tests', 'data', 'random_pauli.tsv' );
            @native = grep { !/\A[#]/x && /\S/x } <$file>;
            close $file;
        }
        my ($index) = $row->{id} =~ /:([0-9]+)\z/x;
        my @keys    = split /\s+/x, $native[0];
        chomp( my $line = $native[$index] );
        my %cells;
        @cells{@keys} = split /\t/x, $line;
        my @stream = @{ words( $cells{words_hex} ) };
        return sub { return shift(@stream) // 0; };
    }
    my $draw = 0;
    my $mask = Math::BigInt->new('18446744073709551615');
    return sub {
        my $z = Math::BigInt->new($slot)->blsft(40)->bxor( number_bits( ++$draw ) );
        for my $stage ( [ 30, '0xbf58476d1ce4e5b9' ], [ 27, '0x94d049bb133111eb' ] ) {
            $z->bxor( $z->copy()->brsft( $stage->[0] ) )->bmul( $stage->[1] )->band($mask);
        }
        return unpack 'Q<', scalar reverse pack 'H*',
            substr( ( '0' x 16 ) . substr( $z->bxor( $z->copy()->brsft(31) )->as_hex(), 2 ), -16 );
    };
}

sub arguments {
    my ($row) = @_;
    my ( $name, $layout, $integers ) = @{ $table[ $row->{number} ] };
    croak 'BadCall' if $layout eq '!';
    my $r    = { words => $row->{args}, at => 0 };
    my @args = map { read_value( $r, $_ ) } split //x, $layout;
    croak 'unused arguments' if $r->{at} != @{ $row->{args} };
    for my $i ( split /,/x, $integers ) {
        next                                    if $i >= @args;
        croak 'integer argument is a reference' if ref $args[$i];
    }
    my $n = ref $args[0] eq 'HASH' ? $args[0]{n} : 0;
    push @args, zero_pauli( $args[1]{n} )
        if $name =~ /\A(?:product|conjugate|conjugate_inverse)\z/x;
    push @args, zero_tableau($n) if $name eq 'compose' || $name eq 'inverse';
    push @args, [ (0) x ( 2 * int( ( $n + 63 ) / 64 ) ) ] if $name eq 'conjugate_inverse';
    if ( $name =~ /\Aparse_/x ) {
        my $capacity      = pop @args;
        my $bits_capacity = $name eq 'parse_tableau' ? pop @args : $capacity;
        push @args, [ (0) x $bits_capacity ], [ (0) x $capacity ];
    }
    if ( $name =~ /\Arandom_/x ) {
        @args = (
            $name eq 'random_clifford' ? zero_tableau( $args[0] ) : zero_pauli( $args[0] ),
            random_source( $args[1], $row )
        );
    }
    push @args, [ (undef) x @{ $args[1] } ] if $name eq 'invert_circuit';
    push @args, [ (undef) x ( 3 * $n ) ]    if $name eq 'pauli_to_z_circuit';
    push @args, zero_tableau($n), [ (undef) x int( ( 5 * $n * $n + 7 * $n ) / 2 ) ]
        if $name eq 'synthesize';
    return \@args;
}

sub result_words {
    my ($value) = @_;
    return map { result_words($_) } @{$value} if ref $value eq 'ARRAY';
    if ( ref $value eq 'HASH' ) {
        return map { number_bits( $value->{$_} // 0 ) } qw(kind a b) if exists $value->{kind};
        my $n = $value->{n};
        my $w = int( ( $n + 63 ) / 64 );

        # Parsers retain caller capacity; the wire contains only the used words.
        return (
            number_bits($n),
            number_bits( $value->{phase} ),
            @{ $value->{x} }[ 0 .. $w - 1 ],
            @{ $value->{z} }[ 0 .. $w - 1 ]
        ) if exists $value->{x};
        return (
            number_bits($n),
            @{ $value->{bits} }[ 0 .. 4 * $n * $w - 1 ],
            @{ $value->{signs} }[ 0 .. int( ( 2 * $n + 63 ) / 64 ) - 1 ]
        );
    }
    return number_bits($value);
}

# Reference codes name logical arguments. C codes count length parameters and
# omit core storage names contained inside descriptors (x, z, bits, signs, w).
sub c_status {
    my ($row)  = @_;
    my $status = $row->{status};
    my $slot   = $status >> 8;
    return $status if !$slot;
    my %positions = (
        parse_pauli          => [ 1, 0, 0 ],
        parse_pauli_reversed => [ 1, 0, 0 ],
        parse_pauli_sparse   => [ 1, 3, 0, 0 ],
        parse_tableau        => [ 1, 0, 0 ],
        write_pauli          => [ 1, 0 ],
        write_pauli_sparse   => [ 1, 0 ],
        write_pauli_reversed => [ 1, 0 ],
        write_tableau        => [ 1, 0 ],
        invert_circuit       => [ 1, 2, 4 ],
        propagate_pauli      => [ 1, 3 ],
        propagate_pauli_back => [ 1, 3 ],
    );
    my $positions = $positions{ $row->{name} };
    return $status                              if !$positions;
    croak 'unknown reference argument position' if $slot > @{$positions};
    return ( $status & 255 ) + 256 * $positions->[ $slot - 1 ];
}

sub compare_call {
    my ($row) = @_;
    my ( $actual, $status, $field ) = ( q{}, 0, '-' );
    my $ok = eval {
        my $args   = arguments($row);
        my $result = Math::RiceMath::Pauli->can( $row->{name} )->( @{$args} );
        if ( $row->{name} eq 'synthesize' || $row->{name} eq 'cancel_inverse_pairs' ) {
            $result = [ $result, [ @{ $args->[-1] }[ 0 .. $result - 1 ] ] ];
        }
        if ( $row->{name} eq 'pauli_to_z_circuit' ) {
            $result = [ @{$result}, [ @{ $args->[-1] }[ 0 .. $result->[0] - 1 ] ] ];
        }
        $result = [ unpack 'C*', $result ] if $row->{name} =~ /\Awrite_/x;
        $actual = join q{,},
            map { unpack 'H*', scalar reverse pack 'Q<', $_ } result_words($result);
        1;
    };
    if ( !$ok ) {
        my $error = $@;
        if ( blessed($error) && $error->isa('Math::RiceMath::Pauli::Error') ) {
            ( $status, $field ) = ( $error->status, $error->field || '-' );
        }
        elsif ( "$error" =~ /\ABadCall\b/x ) { $status = 100; }
        else                                 { return "$row->{id} $row->{name}: $error"; }
    }
    my $expected_status = c_status($row);
    return if $status == $expected_status && $field eq $row->{field} && $actual eq $row->{expected};
    return
        "$row->{id} $row->{name}: status $status/$expected_status, field $field/$row->{field}, equal bits "
        . ( $actual eq $row->{expected} ? 'yes' : 'no' );
}
1;
__END__
=head1 NAME

Replay - Decode native fixture records and replay through public Perl subs

=cut
