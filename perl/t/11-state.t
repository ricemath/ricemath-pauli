package main;
use 5.020;
use strict;
use warnings;
use autodie;
use File::Spec;
use FindBin qw($Bin);
require Test2::V0;
Test2::V0->import();
require Math::RiceMath::Pauli;
Math::RiceMath::Pauli->import(
    qw(zero_state apply_circuit measure_z measure_pauli reset_z expectation
        stabilizer_canonical_form states_equal parse_pauli state_work_len canonical_rows_len
        tableau_bits_len tableau_signs_len)
);

# Given no native C library, when this file loads, then every test skips with the reason.
plan( skip_all =>
        'native C library not found: set RICEMATH_PAULI_LIB to the library file; build it from the capi/ crate (ricemath-pauli-capi) of the ricemath-pauli repository'
) if !eval { Math::RiceMath::Pauli::words(0); 1 };

my %kind = ( H => 0, S => 1, SDG => 2, X => 3, Y => 4, Z => 5, CX => 6, CZ => 7, SWAP => 8 );

sub state_after {
    my ( $n, $text ) = @_;
    my $t = zero_state(
        {   n     => $n,
            bits  => [ (0) x tableau_bits_len($n) ],
            signs => [ (0) x tableau_signs_len($n) ]
        }
    );
    my @gates;
    for my $word ( grep { $_ ne q{-} } split /;/x, $text ) {
        my ( $k, $a, $b ) = split /[ ]/x, $word;
        push @gates, { kind => $kind{$k}, a => $a, b => $b // 0 };
    }
    apply_circuit( $t, \@gates );
    return $t;
}

sub pauli {
    my ($text) = @_;
    return parse_pauli( $text, [0], [0] );
}

# Given the rows of tests/data/state_measure.tsv, when each is replayed, then outcome, randomness and state agree.
my $path = File::Spec->catfile( $Bin, '..', '..', 'tests', 'data', 'state_measure.tsv' );
plan( skip_all => 'tests/data/state_measure.tsv is outside perl/ and is not installed' )
    if !-f $path;
open my $file, '<', $path;
my @rows = grep { !/\A[#]/x && /\S/x } <$file>;
chomp @rows;
close $file;
my ( $bad, $count ) = ( 0, 0 );

for my $line (@rows) {
    my ( $kind, $n, $circuit, $arg, $bit, $outcome, $random, undef, $group ) = split /\t/x, $line;
    my $t     = state_after( $n, $circuit );
    my $work  = [ (0) x state_work_len($n) ];
    my @group = split /,/x, $group;
    my $good  = 1;
    $count++;
    if ( $kind eq 'expect' ) {
        $good = expectation( $t, pauli($arg), $work ) == $outcome;
    }
    else {
        if ( $kind ne 'group' ) {
            my $m
                = $kind eq 'z'     ? measure_z( $t, index( substr( $arg, 1 ), 'Z' ), $bit, $work )
                : $kind eq 'pauli' ? measure_pauli( $t, pauli($arg), $bit, $work )
                :                    reset_z( $t, $arg, $bit, $work );
            $good = $m->[0] == $outcome && $m->[1] == $random;
        }
        $good &&= @group == 2**$n;
        $good &&= !grep { expectation( $t, pauli($_), $work ) != 1 } @group;
    }
    $bad++ if !$good;
}
ok( $count > 1000, 'the file has its rows' );
is( $bad, 0, 'every state row of the reference data agrees' );

# Given a Bell state, when the canonical form and the equality are called, then they give the fixed form.
my $bell  = state_after( 2, 'H 0;CX 0 1' );
my $other = state_after( 2, 'H 1;CX 1 0' );
my $work  = [ (0) x state_work_len(2) ];
my ( $rows, $signs ) = ( [ (0) x canonical_rows_len(2) ], [0] );
stabilizer_canonical_form( $bell, $rows, $signs );
is( [ $rows, $signs ], [ [ 3, 0, 0, 3 ], [0] ], 'canonical form of the Bell state is XX then ZZ' );
is( states_equal( $bell, $other, $work ),                1, 'two circuits of one state are equal' );
is( states_equal( $bell, state_after( 2, '-' ), $work ), 0, 'Bell and zero state differ' );
is( expectation( $bell, pauli('+ZZ'), $work ), 1, 'ZZ has the value 1 on the Bell state' );

# Given an invalid input, when a new function is called, then it throws the error object of the dist.
isa_ok(
    dies( sub { measure_z( $bell, 2, 0, $work ) } ),
    ['Math::RiceMath::Pauli::Error::InvalidInput'],
    'qubit out of range'
);
isa_ok(
    dies( sub { reset_z( $bell, 9, 0, $work ) } ),
    ['Math::RiceMath::Pauli::Error::InvalidInput'],
    'reset qubit out of range'
);
isa_ok(
    dies( sub { measure_pauli( $bell, pauli('+Z'), 0, $work ) } ),
    ['Math::RiceMath::Pauli::Error::SizeMismatch'],
    'Pauli of the wrong size'
);
isa_ok(
    dies( sub { expectation( $bell, pauli('+Z'), $work ) } ),
    ['Math::RiceMath::Pauli::Error::SizeMismatch'],
    'expectation size'
);
isa_ok(
    dies( sub { states_equal( $bell, state_after( 3, '-' ), [ (0) x 12 ] ) } ),
    ['Math::RiceMath::Pauli::Error::SizeMismatch'],
    'states of two sizes'
);
isa_ok(
    dies( sub { measure_z( $bell, 0, 0, [0] ) } ),
    ['Math::RiceMath::Pauli::Error::BufferTooSmall'],
    'work too short'
);
isa_ok(
    dies( sub { stabilizer_canonical_form( $bell, [0], [0] ) } ),
    ['Math::RiceMath::Pauli::Error::SizeMismatch'],
    'rows too short'
);
done_testing();
1;
