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

# C name without the prefix: the reason that the dist has no sub with that name.
my %exceptions = (
    error_kind          => 'an error is an exception object; its kind is the class name',
    error_kind_name     => 'an error is an exception object; its kind is the class name',
    identity            => 'a Pauli string is a hash; parse_pauli makes one from text',
    letter              => 'a Pauli string is a hash; the letter is in its x and z bits',
    set_letter          => 'a Pauli string is a hash; set the bits in x and z',
    tableau_identity    => 'zero_state writes the same tableau',
    tableau_row         => 'a tableau is a hash; write_tableau gives the rows as text',
    state_apply_gate    => 'apply_gate: a state is a tableau hash',
    state_apply_circuit => 'apply_circuit: a state is a tableau hash',
    version             => 'the module variable $Math::RiceMath::Pauli::VERSION',
);

sub missing_names {
    my ( $header, $have ) = @_;
    my %have = map { $_ => 1 } @{$have}, keys %exceptions;
    return [ grep { !$have{$_} } @{$header} ];
}

# The header is outside perl/: skip the whole file before the first test when it is not there.
my $path = File::Spec->catfile( $Bin, '..', '..', 'capi', 'include', 'ricemath_pauli.h' );
plan( skip_all => 'capi/include/ricemath_pauli.h is outside perl/ and is not installed' )
    if !-f $path;

# Given a header with a name that the dist has not, when compared, then the check names it.
is( missing_names( [qw(weight measure_z)], ['weight'] ),
    ['measure_z'], 'a missing function is named' );

# Given the C header, when compared with the exports, then each function is in the dist or has a reason.
open my $file, '<', $path;
my $text = do { local $/ = undef; <$file> };
close $file;
my %names = map { $_ => 1 } $text =~ /\brm_pauli_([a-z0-9_]+)[ ]*\(/gx;
ok( keys %names > 70, 'the header has its functions' );
is( missing_names( [ sort keys %names ], \@Math::RiceMath::Pauli::EXPORT_OK ),
    [], 'every function is in the dist or has a reason' );
ok( ( grep { length $exceptions{$_} } keys %exceptions ) == keys %exceptions,
    'each exception has a reason' );
done_testing();
1;
