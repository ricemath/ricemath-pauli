package main;
use 5.020;
use strict;
use warnings;
use autodie;
use Carp         ();
use Scalar::Util qw(refaddr);
require Test2::V0;
Test2::V0->import();
require Math::RiceMath::Pauli;

use JSON::PP qw(decode_json);

# Given bits emitted by one Rust fixture_results run, when called twice,
# then every binding reproduces the native output, including its phase.
my $cases = <<'NATIVE_CASES';
[["apply_h",[{"n":1,"bits":[1,0,0,1],"signs":[0]},0],{"n":1,"bits":[0,1,1,0],"signs":[0]}],["apply_s",[{"n":1,"bits":[1,0,0,1],"signs":[0]},0],{"n":1,"bits":[1,1,0,1],"signs":[0]}],["apply_s_dag",[{"n":1,"bits":[1,0,0,1],"signs":[0]},0],{"n":1,"bits":[1,1,0,1],"signs":[1]}],["apply_x",[{"n":1,"bits":[1,0,0,1],"signs":[0]},0],{"n":1,"bits":[1,0,0,1],"signs":[2]}],["apply_y",[{"n":1,"bits":[1,0,0,1],"signs":[0]},0],{"n":1,"bits":[1,0,0,1],"signs":[3]}],["apply_z",[{"n":1,"bits":[1,0,0,1],"signs":[0]},0],{"n":1,"bits":[1,0,0,1],"signs":[1]}],["apply_h",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[1,0,0,1],"signs":[0]}],["apply_s",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[0,1,1,1],"signs":[0]}],["apply_s_dag",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[0,1,1,1],"signs":[2]}],["apply_x",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[0,1,1,0],"signs":[1]}],["apply_y",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[0,1,1,0],"signs":[3]}],["apply_z",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[0,1,1,0],"signs":[2]}],["compose",[{"n":1,"bits":[1,0,0,1],"signs":[0]},{"n":1,"bits":[1,0,0,1],"signs":[0]},{"n":1,"bits":[0,0,0,0],"signs":[0]}],{"n":1,"bits":[1,0,0,1],"signs":[0]}],["compose",[{"n":1,"bits":[1,0,0,1],"signs":[0]},{"n":1,"bits":[0,1,1,0],"signs":[0]},{"n":1,"bits":[0,0,0,0],"signs":[0]}],{"n":1,"bits":[0,1,1,0],"signs":[0]}],["inverse",[{"n":1,"bits":[1,0,0,1],"signs":[0]},{"n":1,"bits":[0,0,0,0],"signs":[0]}],{"n":1,"bits":[1,0,0,1],"signs":[0]}],["inverse",[{"n":1,"bits":[0,1,1,0],"signs":[0]},{"n":1,"bits":[0,0,0,0],"signs":[0]}],{"n":1,"bits":[0,1,1,0],"signs":[0]}],["conjugate",[{"n":1,"bits":[0,1,1,1],"signs":[2]},{"n":1,"phase":1,"x":[1],"z":[1]},{"n":1,"phase":3,"x":[0],"z":[0]}],{"n":1,"phase":3,"x":[1],"z":[0]}],["conjugate",[{"n":1,"bits":[0,1,1,0],"signs":[0]},{"n":1,"phase":1,"x":[0],"z":[0]},{"n":1,"phase":1,"x":[0],"z":[0]}],{"n":1,"phase":1,"x":[0],"z":[0]}],["product",[{"n":1,"phase":1,"x":[0],"z":[0]},{"n":1,"phase":0,"x":[0],"z":[0]},{"n":1,"phase":1,"x":[0],"z":[0]}],{"n":1,"phase":1,"x":[0],"z":[0]}],["commutes",[{"n":1,"phase":1,"x":[0],"z":[0]},{"n":1,"phase":0,"x":[0],"z":[0]}],1],["symplectic_inner_product",[{"n":1,"phase":1,"x":[0],"z":[0]},{"n":1,"phase":0,"x":[0],"z":[0]}],0],["product",[{"n":1,"phase":2,"x":[0],"z":[0]},{"n":1,"phase":2,"x":[0],"z":[1]},{"n":1,"phase":0,"x":[0],"z":[0]}],{"n":1,"phase":0,"x":[0],"z":[1]}],["commutes",[{"n":1,"phase":2,"x":[0],"z":[0]},{"n":1,"phase":2,"x":[0],"z":[1]}],1],["symplectic_inner_product",[{"n":1,"phase":2,"x":[0],"z":[0]},{"n":1,"phase":2,"x":[0],"z":[1]}],0],["weight",[{"n":1,"phase":1,"x":[0],"z":[0]}],0],["support",[{"n":1,"phase":1,"x":[0],"z":[0]}],[]],["weight",[{"n":1,"phase":0,"x":[0],"z":[0]}],0],["support",[{"n":1,"phase":0,"x":[0],"z":[0]}],[]],["words",[0],0],["words",[1],1],["tableau_bits_len",[1],4],["tableau_signs_len",[1],1],["tableau_bits_len",[2],8],["tableau_signs_len",[2],1],["is_symplectic",[1,[1,0,0,1]],1],["is_symplectic",[1,[0,1,1,0]],1],["parse_tableau",["+X,+Z",[0,0,0,0],[0]],{"n":1,"bits":[1,0,0,1],"signs":[0]}],["parse_tableau",["+Z,+X",[0,0,0,0],[0]],{"n":1,"bits":[0,1,1,0],"signs":[0]}],["conjugate_inverse",[{"n":1,"bits":[0,1,1,0],"signs":[0]},{"n":1,"phase":0,"x":[1],"z":[1]},{"n":1,"phase":2,"x":[0],"z":[0]},[0,0]],{"n":1,"phase":2,"x":[1],"z":[1]}],["conjugate_inverse",[{"n":1,"bits":[0,1,1,0],"signs":[0]},{"n":1,"phase":1,"x":[1],"z":[1]},{"n":1,"phase":3,"x":[0],"z":[0]},[0,0]],{"n":1,"phase":3,"x":[1],"z":[1]}],["apply_sqrt_x",[{"n":1,"bits":[1,0,0,1],"signs":[2]},0],{"n":1,"bits":[1,0,1,1],"signs":[0]}],["apply_sqrt_x",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[1,1,1,0],"signs":[1]}],["apply_sqrt_x_dag",[{"n":1,"bits":[1,0,0,1],"signs":[2]},0],{"n":1,"bits":[1,0,1,1],"signs":[2]}],["apply_sqrt_x_dag",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[1,1,1,0],"signs":[0]}],["apply_sqrt_y",[{"n":1,"bits":[1,0,0,1],"signs":[2]},0],{"n":1,"bits":[0,1,1,0],"signs":[3]}],["apply_sqrt_y",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[1,0,0,1],"signs":[2]}],["apply_sqrt_y_dag",[{"n":1,"bits":[1,0,0,1],"signs":[2]},0],{"n":1,"bits":[0,1,1,0],"signs":[0]}],["apply_sqrt_y_dag",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[1,0,0,1],"signs":[1]}]]
NATIVE_CASES
my %seen;
for my $row ( @{ decode_json($cases) } ) {
    my ( $name, $args, $want ) = @{$row};
    is( Math::RiceMath::Pauli->can($name)->( @{$args} ), $want, "$name Rust bits" );
    $seen{$name}++;
}

sub clone_zero {
    my ($h) = @_;
    return { map { $_ => ref $h->{$_} ? [ (0) x scalar @{ $h->{$_} } ] : $h->{$_} } keys %{$h} };
}

# These six expected results were emitted by one run of the Rust core.
my $reference
    = q{random_clifford|1|1,0,0,1|3;random_pauli|1|1,1|2;random_pauli_nonidentity|1|1,1|2;random_clifford|2|3,2,1,3,3,0,0,3|2;random_pauli|2|1,1|2;random_pauli_nonidentity|2|1,1|2};
for my $row ( split /;/x, $reference ) {
    my ( $name, $n, $bits, $signs ) = split /\|/x, $row;
    my %want  = ( n => $n );
    my @words = split /,/x, $bits;
    if ( $name eq 'random_clifford' ) { @want{qw(bits signs)} = ( \@words, [$signs] ); }
    else { @want{qw(x z phase)} = ( [ $words[0] ], [ $words[1] ], $signs ); }
    my $want  = \%want;
    my $out   = clone_zero($want);
    my $state = 123;
    my $rng   = $name eq 'random_clifford'
        ? sub {
        $state ^= $state << 13;
        $state ^= $state >> 7;
        $state ^= $state << 17;
        return $state;
        }
        : sub { return 1; };
    is( Math::RiceMath::Pauli->can($name)->( $out, $rng ), $want, "$name Rust n=$n" );
    $seen{$name}++;
}

# Given parsed native tableaux, when written, then text and writer agree.
for my $text ( '+X,+Z', '+Z,-X' ) {
    my $t = Math::RiceMath::Pauli::parse_tableau( $text, [ 0, 0, 0, 0 ], [0] );
    my $written;
    is( Math::RiceMath::Pauli::write_tableau( $t, \$written ), $text, 'text round trip' );
    is( $written,                                              $text, 'writer' );
    $seen{write_tableau}++;
    $seen{parse_tableau}++;
}
my $t = Math::RiceMath::Pauli::parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
my $p = { n => 1, x => [1], z => [0], phase => 0 };

# Given each module's invalid input, when called, then C detail survives.
my $bad_p = { %{$p} };
$bad_p->{phase} = 4;
my @errors = (
    [ weight        => [$bad_p],                                       'InvalidInput' => 'p' ],
    [ apply_h       => [ $t, 1 ],                                      'InvalidInput' => 'q' ],
    [ parse_tableau => [ '?', [], [] ],                                'Parse'        => '' ],
    [ inverse       => [ $t, { %{$t}, n => 2, bits => [ (0) x 8 ] } ], 'SizeMismatch' => 'out' ],
    [ conjugate     => [ $t, { %{$p}, n => 2 }, $p ],                  'SizeMismatch' => 'p' ],
    [ random_pauli_nonidentity => [ $p, sub { return 0; } ],           'InvalidInput' => 'rng' ],
    [ tableau_bits_len         => [0],                                 'InvalidInput' => 'n' ]
);
for my $case (@errors) {
    my ( $name, $args, $kind, $field ) = @{$case};
    my $e = dies( sub { Math::RiceMath::Pauli->can($name)->( @{$args} ) } );
    isa_ok( $e, ["Math::RiceMath::Pauli::Error::$kind"] );
    is( $e->field, $field, "$name field" );
    my %positions
        = qw(weight 0 apply_h 1 inverse 1 conjugate 1 random_pauli_nonidentity 1 tableau_bits_len 0);
    my %kinds = qw(InvalidInput 1 SizeMismatch 2 Parse 4);
    my $pos   = $positions{$name};
    is( $e->position, $pos,                                                      "$name position" );
    is( $e->status,   $kinds{$kind} + ( defined $pos ? 256 * ( $pos + 1 ) : 0 ), "$name status" );
    unlike( $e->reason, qr/\0/x, 'reason is terminated' );
    is( $e->reason,   q{}, "$name reason" )  if $kind eq 'SizeMismatch';
    is( $e->expected, 1,   'expected size' ) if $kind eq 'SizeMismatch';
    is( $e->found,    2,   'found size' )    if $kind eq 'SizeMismatch';
}
for my $name (qw(random_clifford random_pauli random_pauli_nonidentity)) {
    my $original = bless {}, 'CallbackFailure';
    my $calls    = 0;
    my $e        = dies(
        sub {
            Math::RiceMath::Pauli->can($name)->(
                $name eq 'random_clifford' ? $t : $p,
                sub { $calls++; Carp::croak($original); }
            );
        }
    );
    is( refaddr($e), refaddr($original), 'original callback exception' );
    is( $calls,      1,                  'no callback after failure' );
}
for my $name (@Math::RiceMath::Pauli::EXPORT_OK) {
    ok( $seen{$name} && $seen{$name} >= 2, "two valid cases for $name" );
}
open my $pod, '<', 'perl/lib/Math/RiceMath/Pauli.pm';
my $text = do { local $/ = undef; <$pod> };
close $pod;
for my $name (@Math::RiceMath::Pauli::EXPORT_OK) {
    like( $text, qr/\b$name\(/x, "POD $name" );
}
{
    local $ENV{RICEMATH_PAULI_LIB} = '/tmp/ricemath-pauli-missing-library';
    open my $child, '-|', $^X, '-Iperl/lib', '-e',
        'eval {require Math::RiceMath::Pauli; Math::RiceMath::Pauli::words(1)}; print ref($@),q{:},$@';
    my @message = <$child>;
    close $child;
    like(
        join( q{}, @message ),
        qr/LibraryNotFound.*RICEMATH_PAULI_LIB.*repository[ ]default/x,
        'loader names both locations'
    );
}
done_testing();
1;
