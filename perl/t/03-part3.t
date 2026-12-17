package main;
use 5.020;
use strict;
use warnings;
use autodie;
use JSON::PP qw(decode_json);
require Test2::V0;
Test2::V0->import();
require Math::RiceMath::Pauli;

# Given no native C library, when this file loads, then every test skips with the reason.
plan( skip_all =>
        'native C library not found: set RICEMATH_PAULI_LIB to the library file; build it from the capi/ crate (ricemath-pauli-capi) of the ricemath-pauli repository'
) if !eval { Math::RiceMath::Pauli::words(0); 1 };

# Given two valid inputs per binding, when called, then the Rust bits match.
# Expected values below were emitted by one direct Rust-core run.
my $cases = <<'RUST_CASES';
[
["apply_cx",[{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},0,1],{"n":2,"bits":[3,0,2,0,0,1,0,3],"signs":[0]}],
["apply_cx",[{"n":2,"bits":[0,1,2,2,1,0,0,2],"signs":[0]},0,1],{"n":2,"bits":[0,1,2,3,3,0,0,3],"signs":[0]}],
["apply_cz",[{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},0,1],{"n":2,"bits":[1,2,2,1,0,1,0,2],"signs":[0]}],
["apply_cz",[{"n":2,"bits":[0,1,2,2,1,0,0,2],"signs":[0]},0,1],{"n":2,"bits":[0,1,2,3,1,2,0,2],"signs":[0]}],
["apply_swap",[{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},0,1],{"n":2,"bits":[2,0,1,0,0,2,0,1],"signs":[0]}],
["apply_swap",[{"n":2,"bits":[0,1,2,2,1,0,0,2],"signs":[0]},0,1],{"n":2,"bits":[0,2,1,1,2,0,0,1],"signs":[0]}],
["apply_cy",[{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},0,1],{"n":2,"bits":[3,2,2,1,0,1,0,3],"signs":[0]}],
["apply_cy",[{"n":2,"bits":[0,1,2,2,1,0,0,2],"signs":[0]},0,1],{"n":2,"bits":[0,1,2,2,3,2,0,3],"signs":[0]}],
["apply_iswap",[{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},0,1],{"n":2,"bits":[2,3,1,3,0,2,0,1],"signs":[0]}],
["apply_iswap",[{"n":2,"bits":[0,1,2,2,1,0,0,2],"signs":[0]},0,1],{"n":2,"bits":[0,2,1,2,2,3,0,1],"signs":[2]}],
["apply_iswap_dag",[{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},0,1],{"n":2,"bits":[2,3,1,3,0,2,0,1],"signs":[3]}],
["apply_iswap_dag",[{"n":2,"bits":[0,1,2,2,1,0,0,2],"signs":[0]},0,1],{"n":2,"bits":[0,2,1,2,2,3,0,1],"signs":[4]}],
["apply_sqrt_xx",[{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},0,1],{"n":2,"bits":[1,0,2,0,3,1,3,2],"signs":[12]}],
["apply_sqrt_xx",[{"n":2,"bits":[0,1,2,2,1,0,0,2],"signs":[0]},0,1],{"n":2,"bits":[3,1,1,2,1,0,3,2],"signs":[9]}],
["apply_sqrt_xx_dag",[{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},0,1],{"n":2,"bits":[1,0,2,0,3,1,3,2],"signs":[0]}],
["apply_sqrt_xx_dag",[{"n":2,"bits":[0,1,2,2,1,0,0,2],"signs":[0]},0,1],{"n":2,"bits":[3,1,1,2,1,0,3,2],"signs":[2]}],
["apply_sqrt_yy",[{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},0,1],{"n":2,"bits":[2,3,1,3,3,2,3,1],"signs":[3]}],
["apply_sqrt_yy",[{"n":2,"bits":[0,1,2,2,1,0,0,2],"signs":[0]},0,1],{"n":2,"bits":[3,2,2,2,2,3,3,1],"signs":[4]}],
["apply_sqrt_yy_dag",[{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},0,1],{"n":2,"bits":[2,3,1,3,3,2,3,1],"signs":[12]}],
["apply_sqrt_yy_dag",[{"n":2,"bits":[0,1,2,2,1,0,0,2],"signs":[0]},0,1],{"n":2,"bits":[3,2,2,2,2,3,3,1],"signs":[9]}],
["apply_sqrt_zz",[{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},0,1],{"n":2,"bits":[1,3,2,3,0,1,0,2],"signs":[0]}],
["apply_sqrt_zz",[{"n":2,"bits":[0,1,2,2,1,0,0,2],"signs":[0]},0,1],{"n":2,"bits":[0,1,2,1,1,3,0,2],"signs":[2]}],
["apply_sqrt_zz_dag",[{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},0,1],{"n":2,"bits":[1,3,2,3,0,1,0,2],"signs":[3]}],
["apply_sqrt_zz_dag",[{"n":2,"bits":[0,1,2,2,1,0,0,2],"signs":[0]},0,1],{"n":2,"bits":[0,1,2,1,1,3,0,2],"signs":[4]}],
["apply_circuit",[{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},[{"kind":0,"a":0,"b":0},{"kind":6,"a":0,"b":1},{"kind":1,"a":1,"b":0}]],{"n":2,"bits":[0,1,2,2,3,2,0,3],"signs":[0]}],
["apply_gate",[{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},{"kind":0,"a":0,"b":0}],{"n":2,"bits":[0,1,2,0,1,0,0,2],"signs":[0]}],
["synthesize",[{"n":2,"bits":[0,1,2,2,3,2,0,3],"signs":[0]},{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},[{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0}]],7,2,[{"kind":5,"a":1,"b":0},{"kind":3,"a":0,"b":0},{"kind":0,"a":1,"b":0},{"kind":6,"a":1,"b":0},{"kind":0,"a":1,"b":0},{"kind":2,"a":1,"b":0},{"kind":0,"a":0,"b":0}]],
["invert_circuit",[2,[{"kind":0,"a":0,"b":0},{"kind":6,"a":0,"b":1},{"kind":1,"a":1,"b":0}],[{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0}]],[{"kind":2,"a":1,"b":0},{"kind":6,"a":0,"b":1},{"kind":0,"a":0,"b":0}]],
["cancel_inverse_pairs",[2,[{"kind":0,"a":0,"b":0},{"kind":6,"a":0,"b":1},{"kind":6,"a":0,"b":1},{"kind":0,"a":0,"b":0},{"kind":1,"a":1,"b":0}]],1,1,[{"kind":1,"a":1,"b":0}]],
["propagate_pauli",[[{"kind":0,"a":0,"b":0},{"kind":6,"a":0,"b":1},{"kind":1,"a":1,"b":0}],{"n":2,"x":[1],"z":[3],"phase":3}],{"n":2,"x":[3],"z":[0],"phase":3}],
["propagate_pauli_back",[[{"kind":0,"a":0,"b":0},{"kind":6,"a":0,"b":1},{"kind":1,"a":1,"b":0}],{"n":2,"x":[1],"z":[3],"phase":3}],{"n":2,"x":[2],"z":[3],"phase":3}],
["apply_circuit",[{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},[{"kind":2,"a":0,"b":0},{"kind":8,"a":0,"b":1},{"kind":0,"a":1,"b":0}]],{"n":2,"bits":[2,2,1,0,2,0,0,1],"signs":[0]}],
["apply_gate",[{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},{"kind":2,"a":0,"b":0}],{"n":2,"bits":[1,1,2,0,0,1,0,2],"signs":[1]}],
["synthesize",[{"n":2,"bits":[2,2,1,0,2,0,0,1],"signs":[0]},{"n":2,"bits":[1,0,2,0,0,1,0,2],"signs":[0]},[{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0}]],6,2,[{"kind":5,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":2,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":8,"a":0,"b":1},{"kind":2,"a":1,"b":0}]],
["invert_circuit",[2,[{"kind":2,"a":0,"b":0},{"kind":8,"a":0,"b":1},{"kind":0,"a":1,"b":0}],[{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0}]],[{"kind":0,"a":1,"b":0},{"kind":8,"a":0,"b":1},{"kind":1,"a":0,"b":0}]],
["cancel_inverse_pairs",[2,[{"kind":2,"a":0,"b":0},{"kind":8,"a":0,"b":1},{"kind":8,"a":0,"b":1},{"kind":1,"a":0,"b":0},{"kind":0,"a":1,"b":0}]],1,1,[{"kind":0,"a":1,"b":0}]],
["propagate_pauli",[[{"kind":2,"a":0,"b":0},{"kind":8,"a":0,"b":1},{"kind":0,"a":1,"b":0}],{"n":2,"x":[1],"z":[3],"phase":3}],{"n":2,"x":[0],"z":[3],"phase":3}],
["propagate_pauli_back",[[{"kind":2,"a":0,"b":0},{"kind":8,"a":0,"b":1},{"kind":0,"a":1,"b":0}],{"n":2,"x":[1],"z":[3],"phase":3}],{"n":2,"x":[3],"z":[3],"phase":3}],
["parse_pauli",["-iXYZ",[0],[0]],{"n":3,"x":[3],"z":[6],"phase":3}],
["parse_pauli_sparse",["-iX0*Y1*Z2",3,[0],[0]],{"n":3,"x":[3],"z":[6],"phase":3}],
["parse_pauli_reversed",["-iZYX",[0],[0]],{"n":3,"x":[3],"z":[6],"phase":3}],
["write_pauli",[{"n":3,"x":[3],"z":[6],"phase":3}],"-iXYZ"],
["write_pauli_sparse",[{"n":3,"x":[3],"z":[6],"phase":3}],"-iX0*Y1*Z2"],
["write_pauli_reversed",[{"n":3,"x":[3],"z":[6],"phase":3}],"-iZYX"],
["parse_pauli",["+XIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIY",[0,0],[0,0]],{"n":65,"x":[1,1],"z":[0,1],"phase":0}],
["parse_pauli_sparse",["+X0*Y64",65,[0,0],[0,0]],{"n":65,"x":[1,1],"z":[0,1],"phase":0}],
["parse_pauli_reversed",["+YIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIX",[0,0],[0,0]],{"n":65,"x":[1,1],"z":[0,1],"phase":0}],
["write_pauli",[{"n":65,"x":[1,1],"z":[0,1],"phase":0}],"+XIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIY"],
["write_pauli_sparse",[{"n":65,"x":[1,1],"z":[0,1],"phase":0}],"+X0*Y64"],
["write_pauli_reversed",[{"n":65,"x":[1,1],"z":[0,1],"phase":0}],"+YIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIX"],
["pauli_to_z_circuit",[{"n":2,"x":[1],"z":[1],"phase":0},[{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0}]],[2,0],1,[{"kind":2,"a":0,"b":0},{"kind":0,"a":0,"b":0}]],
["pauli_to_z_circuit",[{"n":2,"x":[2],"z":[2],"phase":2},[{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0},{"kind":0,"a":0,"b":0}]],[3,1],1,[{"kind":2,"a":1,"b":0},{"kind":0,"a":1,"b":0},{"kind":3,"a":1,"b":0}]],
["synthesis_bound",[1],6],
["pauli_to_z_bound",[1],3],
["synthesis_bound",[2],17],
["pauli_to_z_bound",[2],6]
]
RUST_CASES
my %seen;
for my $case ( @{ decode_json($cases) } ) {
    my ( $name, $args, $want, $slot, $prefix ) = @{$case};
    my $fn = Math::RiceMath::Pauli->can($name);
    ok( $fn, "$name exists" );
    next if !$fn;
    my $written;
    push @{$args}, \$written if $name =~ /\Awrite_pauli/x;
    is( $fn->( @{$args} ), $want, "$name Rust result" );
    is( $written,          $want, "$name writer storage" ) if $name =~ /\Awrite_pauli/x;
    is( [ @{ $args->[$slot] }[ 0 .. $#{$prefix} ] ], $prefix, "$name gate bits" )
        if defined $slot;
    is( $args->[1],
        { n => 2, bits => [ 1, 0, 2, 0, 0, 1, 0, 2 ], signs => [0] },
        'identity scratch'
    ) if $name eq 'synthesize';
    $seen{$name}++;
}
for my $name ( keys %seen ) { is( $seen{$name}, 2, "two inputs for $name" ); }
is( scalar keys %seen, 28, 'all part 3 functions covered' );

# Given invalid input in each module, when called, then the complete C detail survives.
my $t      = { n => 2, bits => [ 1, 0, 2, 0, 0, 1, 0, 2 ], signs => [0] };
my @errors = (
    [   'parse_pauli',
        [ '?', [0], [0] ],
        'Parse',
        [   4,     4,     'parse', '', 'a Pauli string starts with a sign or a letter I, X, Y or Z',
            undef, undef, undef,   0
        ]
    ],
    [   'apply_cx',
        [ $t, 0, 0 ],
        'InvalidInput',
        [   1,     1,     'invalid_input', 'gate', 'the two qubits of a two-qubit gate must differ',
            undef, undef, undef,           undef
        ]
    ],
    [   'apply_gate', [ $t, { kind => 9 } ],
        'InvalidInput',
        [ 513, 1, 'invalid_input', 'gate', 'unknown gate kind', 1, undef, undef, undef ]
    ],
    [   'synthesize', [ $t, { %{$t}, bits => [ @{ $t->{bits} } ], signs => [0] }, [] ],
        'BufferTooSmall', [ 5, 5, 'buffer_too_small', '', '', undef, 17, 0, undef ]
    ],
);
for my $case (@errors) {
    my ( $name, $args, $class, $want ) = @{$case};
    my $e = dies( sub { Math::RiceMath::Pauli->can($name)->( @{$args} ) } );
    isa_ok( $e, [ 'Math::RiceMath::Pauli::Error::' . $class ] );
    is( [ map { $e->$_ } qw(status kind kind_name field reason position expected found index) ],
        $want, "$name C detail" );
    is( [ $e->expected_value, $e->found_value ], [ undef, undef ], 'unset numeric fields' );
}

# Given empty circuits and caller-owned buffers, when used, then identities and capacities hold.
is( Math::RiceMath::Pauli::apply_circuit( $t, [] ),       $t, 'empty circuit' );
is( Math::RiceMath::Pauli::invert_circuit( 2, [], [] ),   [], 'empty inverse' );
is( Math::RiceMath::Pauli::cancel_inverse_pairs( 2, [] ), 0,  'empty cancellation' );
my $p = { n => 65, x => [ 0, 1 ], z => [ 0, 1 ], phase => 2 };
my $g = [ (undef) x Math::RiceMath::Pauli::pauli_to_z_bound(65) ];
my ( $count, $target ) = @{ Math::RiceMath::Pauli::pauli_to_z_circuit( $p, $g ) };
is( $target, 64, 'target across word boundary' );
Math::RiceMath::Pauli::propagate_pauli( [ @{$g}[ 0 .. $count - 1 ] ], $p );
is( $p, { n => 65, x => [ 0, 0 ], z => [ 0, 1 ], phase => 0 }, 'positive Z across word boundary' );
my $e = dies( sub { Math::RiceMath::Pauli::parse_pauli( '+X', [0], [] ) } );
isa_ok( $e, ['Math::RiceMath::Pauli::Error::SizeMismatch'] );
is( [ $e->field, $e->expected, $e->found ], [ 'z', 1, 0 ], 'unequal parse buffers rejected' );

# Given const gates or invalid circuits, when dispatched, then input storage stays unchanged.
my $single = { kind => 0 };
Math::RiceMath::Pauli::apply_gate( $t, $single );
is( $single, { kind => 0 }, 'single gate input untouched' );
my $input = [ { kind => 1, a => 0 } ];
Math::RiceMath::Pauli::apply_circuit( $t, $input );
is( $input, [ { kind => 1, a => 0 } ], 'circuit input untouched' );
my $before = [ @{ $t->{bits} } ];
$e = dies(
    sub {
        Math::RiceMath::Pauli::apply_circuit( $t,
            [ { kind => 0 }, { kind => 6, a => 0, b => 2 } ] );
    }
);
isa_ok( $e, ['Math::RiceMath::Pauli::Error::InvalidInput'] );
is( $t->{bits}, $before, 'invalid later gate preserves tableau' );
$e = dies( sub { Math::RiceMath::Pauli::parse_pauli( '+X', [], [] ) } );
isa_ok( $e, ['Math::RiceMath::Pauli::Error::BufferTooSmall'] );
is( [ $e->expected, $e->found ], [ 1, 0 ], 'short parse storage' );
my $out = [];
$e = dies( sub { Math::RiceMath::Pauli::invert_circuit( 2, $input, $out ) } );
isa_ok( $e, ['Math::RiceMath::Pauli::Error::SizeMismatch'] );
is( [ $e->field, $e->expected, $e->found ], [ 'out', 1, 0 ], 'short inverse output' );
is( $out,                                   [],              'inverse error preserves output' );

# Given POD, when exports are examined, then every name has a signature.
open my $pod, '<', $INC{'Math/RiceMath/Pauli.pm'};
my $text = do { local $/ = undef; <$pod> };
close $pod;
$text =~ s/.*__END__//sx;
for my $name (@Math::RiceMath::Pauli::EXPORT_OK) {
    like( $text, qr/\b$name\(/x, "POD $name" );
}
done_testing();
1;
