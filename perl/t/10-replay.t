package main;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use FindBin qw($Bin);
use lib "$Bin/lib";
require Test2::V0;
Test2::V0->import();
use Replay;

# Given the repository data file is outside perl/ and absent, when the test loads, then it skips with the reason.
plan( skip_all => 'tests/data/random_pauli.tsv is outside perl/ and is not installed' )
    if !-f File::Spec->catfile( $Bin, '..', '..', 'tests', 'data', 'random_pauli.tsv' );

# Given no results file named by the environment, when the file is needed, then the test skips with the reason.
plan( skip_all => 'RICEMATH_PAULI_RESULTS does not name a readable results file' )
    if !defined $ENV{RICEMATH_PAULI_RESULTS}
    || !-f $ENV{RICEMATH_PAULI_RESULTS};

# Given no native C library, when this file loads, then every test skips with the reason.
plan( skip_all =>
        'native C library not found: set RICEMATH_PAULI_LIB to the library file; build it from the capi/ crate (ricemath-pauli-capi) of the ricemath-pauli repository'
) if !eval { Math::RiceMath::Pauli::words(0); 1 };

# Given no results variable, when reading, then the failure names the variable.
{
    local $ENV{RICEMATH_PAULI_RESULTS} = undef;
    like(
        dies( sub { Replay::read_rows() } ),
        qr/RICEMATH_PAULI_RESULTS/x,
        'results environment is required'
    );
}

# Given Rust records, when replayed, then status, result bits and detail field agree.
my ( $rows,        $end ) = Replay::read_rows();
my ( %seen,        %cases, %types );
my ( $differences, $translated ) = ( 0, 0 );
for my $row ( @{$rows} ) {
    $seen{ $row->{name} }++;
    $types{ $row->{type} }++;
    my $key = join q{:}, @{$row}{qw(type id name)};
    croak "duplicate replay row: $key" if $cases{$key}++;
    $translated++                      if Replay::c_status($row) != $row->{status};
    my $message = Replay::compare_call($row);
    note($message) if defined $message && ++$differences <= 10;
}
note( scalar @{$rows} . " replay lines; $differences differences; " . join q{, },
    map {"$_=$types{$_}"} sort keys %types );
is( $differences, 0, 'every R line has equal status, bits and detail field' );
note("$translated reference rows translated to C argument positions");

# Given the file, when counted, then END agrees and every function has a line.
is( scalar @{$rows},     $end,                        'R count equals END' );
is( [ sort keys %seen ], [ sort( Replay::names() ) ], 'every ABI function has a line' );

# The state functions are replayed from tests/data/state_measure.tsv by t/11-state.t, with their work memory.
my %state_subs = map { $_ => 1 }
    qw(state_work_len canonical_rows_len zero_state measure_z measure_pauli reset_z expectation stabilizer_canonical_form states_equal);
is( [ sort grep { !$seen{$_} && !$state_subs{$_} } @Math::RiceMath::Pauli::EXPORT_OK ],
    [], 'every public sub has a replay line' );

# Given a valid replay row, when one expected field changes, then comparison fails.
my ($sample) = grep { $_->{name} eq 'words' && !$_->{status} } @{$rows};
for my $changed (qw(status field expected)) {
    my %mutant = %{$sample};
    $mutant{$changed} = $changed eq 'status' ? $sample->{status} + 1 : 'changed';
    ok( defined Replay::compare_call( \%mutant ), "detect changed $changed" );
}

# Given logical positions, when translated, then only the position bits change.
for my $case (
    [ 'parse_pauli_sparse', 2, 3 ],
    [ 'invert_circuit',     3, 4 ],
    [ 'propagate_pauli',    2, 3 ],
    [ 'write_pauli',        2, 0 ],
    [ 'parse_tableau',      3, 0 ],
    [ 'apply_h',            2, 2 ],
    )
{
    my ( $name, $logical, $c ) = @{$case};
    for my $kind ( 1 .. 8 ) {
        is( Replay::c_status( { name => $name, status => 256 * $logical + $kind } ),
            256 * $c + $kind,
            "$name preserves kind $kind"
        );
    }
}
for my $status ( 0, 1, 3, 4, 5, 100 ) {
    is( Replay::c_status( { name => 'parse_pauli', status => $status } ),
        $status, 'unpositioned statuses stay exact' );
}
done_testing();
1;
