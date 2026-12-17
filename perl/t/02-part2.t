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

# Given no native C library, when this file loads, then every test skips with the reason.
plan( skip_all =>
        'native C library not found: set RICEMATH_PAULI_LIB to the library file; build it from the capi/ crate (ricemath-pauli-capi) of the ricemath-pauli repository'
) if !eval { Math::RiceMath::Pauli::words(0); 1 };
my $LIB_DIR = $INC{'Math/RiceMath/Pauli.pm'};
$LIB_DIR =~ s{/Math/RiceMath/Pauli[.]pm\z}{}x;

use JSON::PP qw(decode_json);

# Given unavailable FFI dependencies, when the internal module loads, then it defers them until a call.
open my $child, '-|', $^X, "-I$LIB_DIR", '-e',
    'unshift @INC, sub { die "unexpected FFI load" if $_[1] =~ m{\AFFI/}; return; };'
    . 'eval { require Math::RiceMath::Pauli::FFI }; print $@ ? q{eager} : q{loaded};';
my @dependency_message = <$child>;
close $child;
is( join( q{}, @dependency_message ), 'loaded', 'FFI dependencies load only on invocation' );

# Given bits emitted by one Rust fixture_results run, when called twice,
# then every binding reproduces the native output, including its phase.
my $cases = <<'NATIVE_CASES';
[["apply_h",[{"n":1,"bits":[1,0,0,1],"signs":[0]},0],{"n":1,"bits":[0,1,1,0],"signs":[0]}],["apply_s",[{"n":1,"bits":[1,0,0,1],"signs":[0]},0],{"n":1,"bits":[1,1,0,1],"signs":[0]}],["apply_s_dag",[{"n":1,"bits":[1,0,0,1],"signs":[0]},0],{"n":1,"bits":[1,1,0,1],"signs":[1]}],["apply_x",[{"n":1,"bits":[1,0,0,1],"signs":[0]},0],{"n":1,"bits":[1,0,0,1],"signs":[2]}],["apply_y",[{"n":1,"bits":[1,0,0,1],"signs":[0]},0],{"n":1,"bits":[1,0,0,1],"signs":[3]}],["apply_z",[{"n":1,"bits":[1,0,0,1],"signs":[0]},0],{"n":1,"bits":[1,0,0,1],"signs":[1]}],["apply_h",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[1,0,0,1],"signs":[0]}],["apply_s",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[0,1,1,1],"signs":[0]}],["apply_s_dag",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[0,1,1,1],"signs":[2]}],["apply_x",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[0,1,1,0],"signs":[1]}],["apply_y",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[0,1,1,0],"signs":[3]}],["apply_z",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[0,1,1,0],"signs":[2]}],["compose",[{"n":1,"bits":[1,0,0,1],"signs":[0]},{"n":1,"bits":[1,0,0,1],"signs":[0]},{"n":1,"bits":[0,0,0,0],"signs":[0]}],{"n":1,"bits":[1,0,0,1],"signs":[0]}],["compose",[{"n":1,"bits":[1,0,0,1],"signs":[0]},{"n":1,"bits":[0,1,1,0],"signs":[0]},{"n":1,"bits":[0,0,0,0],"signs":[0]}],{"n":1,"bits":[0,1,1,0],"signs":[0]}],["inverse",[{"n":1,"bits":[1,0,0,1],"signs":[0]},{"n":1,"bits":[0,0,0,0],"signs":[0]}],{"n":1,"bits":[1,0,0,1],"signs":[0]}],["inverse",[{"n":1,"bits":[0,1,1,0],"signs":[0]},{"n":1,"bits":[0,0,0,0],"signs":[0]}],{"n":1,"bits":[0,1,1,0],"signs":[0]}],["conjugate",[{"n":1,"bits":[0,1,1,1],"signs":[2]},{"n":1,"phase":1,"x":[1],"z":[1]},{"n":1,"phase":3,"x":[0],"z":[0]}],{"n":1,"phase":3,"x":[1],"z":[0]}],["conjugate",[{"n":1,"bits":[0,1,1,0],"signs":[0]},{"n":1,"phase":1,"x":[0],"z":[0]},{"n":1,"phase":1,"x":[0],"z":[0]}],{"n":1,"phase":1,"x":[0],"z":[0]}],["product",[{"n":1,"phase":1,"x":[0],"z":[0]},{"n":1,"phase":0,"x":[0],"z":[0]},{"n":1,"phase":1,"x":[0],"z":[0]}],{"n":1,"phase":1,"x":[0],"z":[0]}],["commutes",[{"n":1,"phase":1,"x":[0],"z":[0]},{"n":1,"phase":0,"x":[0],"z":[0]}],1],["symplectic_inner_product",[{"n":1,"phase":1,"x":[0],"z":[0]},{"n":1,"phase":0,"x":[0],"z":[0]}],0],["product",[{"n":1,"phase":2,"x":[0],"z":[0]},{"n":1,"phase":2,"x":[0],"z":[1]},{"n":1,"phase":0,"x":[0],"z":[0]}],{"n":1,"phase":0,"x":[0],"z":[1]}],["commutes",[{"n":1,"phase":2,"x":[0],"z":[0]},{"n":1,"phase":2,"x":[0],"z":[1]}],1],["symplectic_inner_product",[{"n":1,"phase":2,"x":[0],"z":[0]},{"n":1,"phase":2,"x":[0],"z":[1]}],0],["weight",[{"n":1,"phase":1,"x":[0],"z":[0]}],0],["support",[{"n":1,"phase":1,"x":[0],"z":[0]}],[]],["weight",[{"n":1,"phase":0,"x":[0],"z":[0]}],0],["support",[{"n":1,"phase":0,"x":[0],"z":[0]}],[]],["words",[0],0],["words",[1],1],["tableau_bits_len",[1],4],["tableau_signs_len",[1],1],["tableau_bits_len",[2],8],["tableau_signs_len",[2],1],["is_symplectic",[1,[1,0,0,1]],1],["is_symplectic",[1,[0,1,1,0]],1],["parse_tableau",["+X,+Z",[0,0,0,0],[0]],{"n":1,"bits":[1,0,0,1],"signs":[0]}],["parse_tableau",["+Z,+X",[0,0,0,0],[0]],{"n":1,"bits":[0,1,1,0],"signs":[0]}],["conjugate_inverse",[{"n":1,"bits":[0,1,1,0],"signs":[0]},{"n":1,"phase":0,"x":[1],"z":[1]},{"n":1,"phase":2,"x":[0],"z":[0]},[0,0]],{"n":1,"phase":2,"x":[1],"z":[1]}],["conjugate_inverse",[{"n":1,"bits":[0,1,1,0],"signs":[0]},{"n":1,"phase":1,"x":[1],"z":[1]},{"n":1,"phase":3,"x":[0],"z":[0]},[0,0]],{"n":1,"phase":3,"x":[1],"z":[1]}],["apply_sqrt_x",[{"n":1,"bits":[1,0,0,1],"signs":[2]},0],{"n":1,"bits":[1,0,1,1],"signs":[0]}],["apply_sqrt_x",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[1,1,1,0],"signs":[1]}],["apply_sqrt_x_dag",[{"n":1,"bits":[1,0,0,1],"signs":[2]},0],{"n":1,"bits":[1,0,1,1],"signs":[2]}],["apply_sqrt_x_dag",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[1,1,1,0],"signs":[0]}],["apply_sqrt_y",[{"n":1,"bits":[1,0,0,1],"signs":[2]},0],{"n":1,"bits":[0,1,1,0],"signs":[3]}],["apply_sqrt_y",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[1,0,0,1],"signs":[2]}],["apply_sqrt_y_dag",[{"n":1,"bits":[1,0,0,1],"signs":[2]},0],{"n":1,"bits":[0,1,1,0],"signs":[0]}],["apply_sqrt_y_dag",[{"n":1,"bits":[0,1,1,0],"signs":[0]},0],{"n":1,"bits":[1,0,0,1],"signs":[1]}],["write_tableau",[{"n":1,"bits":[1,0,0,1],"signs":[0]}],"+X,+Z"],["write_tableau",[{"n":1,"bits":[0,1,1,0],"signs":[0]}],"+Z,+X"]]
NATIVE_CASES
my %seen;
for my $row ( @{ decode_json($cases) } ) {
    my ( $name, $args, $want ) = @{$row};
    my $written;
    push @{$args}, \$written if $name eq 'write_tableau';
    is( Math::RiceMath::Pauli->can($name)->( @{$args} ), $want, "$name Rust bits" );
    is( $written, $want, 'writer storage' ) if $name eq 'write_tableau';
    $seen{$name}++;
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
    my $want = \%want;
    my $out  = {%want};
    $out->{$_} = [ (0) x scalar @{ $out->{$_} } ] for grep { ref $out->{$_} } keys %{$out};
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

my $t = Math::RiceMath::Pauli::parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
my $p = { n => 1, x => [1], z => [0], phase => 0 };

# Given each module's invalid input, when called, then C detail survives.
my $bad_p = { %{$p} };
$bad_p->{phase} = 4;
my @errors = (
    [ weight        => [$bad_p],                                   'InvalidInput' => 'p',   257 ],
    [ apply_h       => [ $t, 1 ],                                  'InvalidInput' => 'q',   513 ],
    [ parse_tableau => [ '?', [], [] ],                            'Parse'        => '',    4 ],
    [ inverse   => [ $t, { %{$t}, n => 2, bits => [ (0) x 8 ] } ], 'SizeMismatch' => 'out', 514 ],
    [ conjugate => [ $t, { %{$p}, n => 2 }, $p ],                  'SizeMismatch' => 'p',   514 ],
    [ random_pauli_nonidentity => [ $p, sub { return 0; } ],       'InvalidInput' => 'rng', 513 ],
    [ tableau_bits_len         => [0],                             'InvalidInput' => 'n',   257 ]
);
for my $case (@errors) {
    my ( $name, $args, $kind, $field, $status ) = @{$case};
    my $e = dies( sub { Math::RiceMath::Pauli->can($name)->( @{$args} ) } );
    isa_ok( $e, ["Math::RiceMath::Pauli::Error::$kind"] );
    is( $e->field,    $field,                                          "$name field" );
    is( $e->position, ( $status >> 8 ) ? ( $status >> 8 ) - 1 : undef, "$name position" );
    is( $e->status,   $status,                                         "$name status" );
    unlike( $e->reason, qr/\0/x, 'reason is terminated' );
    is( $e->reason,   q{}, "$name reason" )  if $kind eq 'SizeMismatch';
    is( $e->expected, 1,   'expected size' ) if $kind eq 'SizeMismatch';
    is( $e->found,    2,   'found size' )    if $kind eq 'SizeMismatch';
}
for my $name (qw(random_clifford random_pauli random_pauli_nonidentity)) {
    my $original = bless {}, 'CallbackFailure';
    my $calls    = 0;
    my $out      = $name eq 'random_clifford' ? $t : $p;
    my $callback = sub { $calls++; Carp::croak($original); };
    my $e        = dies( sub { Math::RiceMath::Pauli->can($name)->( $out, $callback ) } );
    is( refaddr($e), refaddr($original), 'original callback exception' );
    is( $calls,      1,                  'no callback after failure' );
}

# Part 2 owns these bindings; later parts check their own valid input coverage.
my @part2 = qw(words tableau_bits_len tableau_signs_len weight support product
    symplectic_inner_product commutes is_symplectic conjugate compose inverse
    conjugate_inverse random_clifford random_pauli random_pauli_nonidentity
    apply_h apply_s apply_s_dag apply_x apply_y apply_z apply_sqrt_x apply_sqrt_x_dag
    apply_sqrt_y apply_sqrt_y_dag parse_tableau write_tableau);
for my $name (@part2) {
    ok( $seen{$name} && $seen{$name} >= 2, "two valid cases for $name" );
}
open my $pod, '<', $INC{'Math/RiceMath/Pauli.pm'};
my $text = do { local $/ = undef; <$pod> };
close $pod;
for my $name (@Math::RiceMath::Pauli::EXPORT_OK) {
    like( $text, qr/\b$name\(/x, "POD $name" );
}
{
    local $ENV{RICEMATH_PAULI_LIB} = '/tmp/ricemath-pauli-missing-library';
    open my $child, '-|', $^X, "-I$LIB_DIR", '-e',
        'eval {require Math::RiceMath::Pauli; Math::RiceMath::Pauli::words(1)}; print ref($@),q{:},$@';
    my @message = <$child>;
    close $child;
    like(
        join( q{}, @message ),
        qr/LibraryNotFound.*RICEMATH_PAULI_LIB.*missing[ ]path/x,
        'loader names the variable and the missing path'
    );
}
done_testing();
1;
