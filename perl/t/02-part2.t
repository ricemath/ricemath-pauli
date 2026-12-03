package main;
use 5.020;
use strict;
use warnings;
## no critic (TestingAndDebugging::ProhibitNoWarnings) -- Native ABI words require 64-bit hexadecimal conversion.
no warnings 'portable';
use autodie;
use Carp                  ();
use Math::RiceMath::Pauli ();
require Test2::V0;
Test2::V0->import();

# Given native results from one Rust run (the gate's fixture_results example),
# when each binding runs on two valid inputs, then every output word agrees.
my @names
    = qw(words tableau_bits_len tableau_signs_len synthesis_bound identity letter set_letter weight support product symplectic_inner_product commutes apply_h apply_s apply_s_dag apply_x apply_y apply_z apply_cx apply_cz apply_swap tableau_identity is_symplectic tableau_row apply_gate apply_circuit conjugate compose inverse random_clifford synthesize parse_pauli write_pauli parse_tableau write_tableau apply_sqrt_x apply_sqrt_x_dag apply_sqrt_y apply_sqrt_y_dag conjugate_inverse random_pauli random_pauli_nonidentity);
sub numeric {
    my ($hex) = @_;
    return unpack 'd', pack 'H*', join q{}, reverse unpack '(a2)*', $hex;
}

sub descriptor {
    my ( $v, $tableau ) = @_;
    my $n = numeric( shift @{$v} );
    my $w = int( ( $n + 63 ) / 64 );
    return {
        n     => $n,
        bits  => [ map { hex shift @{$v} } 1 .. 4 * $n * $w ],
        signs => [ map { hex shift @{$v} } 1 .. int( ( 2 * $n + 63 ) / 64 ) ]
        }
        if $tableau;
    return {
        n     => $n,
        phase => numeric( shift @{$v} ),
        x     => [ map { hex shift @{$v} } 1 .. $w ],
        z     => [ map { hex shift @{$v} } 1 .. $w ]
    };
}
is( scalar @Math::RiceMath::Pauli::EXPORT_OK, 28, 'all bindings exist' );
my %seen;

sub replay {
    my ( $line, $seen ) = @_;
    my %seen = %{$seen};
    local $_ = $line;
    my ( $tag, $kind, $id, $case, $input, $output, $status ) = split /\t/x;
    return if !defined $id;
    my $name = $names[$id] // return;
    return if $tag ne 'R' || $status != 0 || $seen{$name} && $seen{$name} >= 2;
    my $sub = Math::RiceMath::Pauli->can($name) or return;
    return if $name =~ /random|write/x;
    my @v = split /,/x, $input;
    my @o = split /,/x, $output;
    my ( @args, $want );

    if ( $id == 33 ) {
        my $len  = numeric( shift @v );
        my $text = join q{}, map { chr numeric( shift @v ) } 1 .. $len;
        $want = descriptor( \@o, 1 );
        @args
            = ( $text, [ (0) x scalar @{ $want->{bits} } ], [ (0) x scalar @{ $want->{signs} } ] );
    }
    ## no critic (ControlStructures::ProhibitCascadingIfElse) -- Decode the native ABI function families.
    elsif ( $id < 3 ) { @args = ( numeric( $v[0] ) ); $want = numeric( $o[0] ); }
    elsif ( $id == 22 ) {
        my $n = numeric( shift @v );
        @args = ( $n, [ map { hex $_ } @v ] );
        $want = numeric( $o[0] );
    }
    elsif ( $id >= 7 && $id <= 11 ) {
        @args = ( descriptor( \@v, 0 ) );
        push @args, descriptor( \@v, 0 ) if $id >= 9;
        $want
            = $id == 8 ? [ map { numeric($_) } @o ]
            : $id == 9 ? descriptor( \@o, 0 )
            :            numeric( $o[0] );
        push @args, descriptor( [ split /,/x, $output ], 0 ) if $id == 9;
    }
    else {
        return
            if !( $id == 26
            || $id == 27
            || $id == 28
            || $id >= 35 && $id <= 39
            || $id >= 12 && $id <= 17 );
        @args = ( descriptor( \@v, 1 ) );
        push @args, descriptor( \@v, $id == 27 ) if $id == 26 || $id == 27 || $id == 39;
        $want = descriptor( \@o, $id != 26 && $id != 39 );
        push @args, descriptor( [ split /,/x, $output ], $id != 26 && $id != 39 )
            if $id == 26 || $id == 27 || $id == 28 || $id == 39;
        push @args, [ 0, 0 ]            if $id == 39;
        push @args, numeric( shift @v ) if $id >= 12 && $id <= 17 || $id >= 35 && $id <= 38;
    }
    is( $sub->(@args), $want, "$name native $case" );
    $seen->{$name}++;
    return;
}
open my $stream, '<', $ENV{RICEMATH_PAULI_RESULTS};
my @rows = <$stream>;
close $stream;
replay( $_, \%seen ) for @rows;
for my $name (@Math::RiceMath::Pauli::EXPORT_OK) {
    ok( Math::RiceMath::Pauli->can($name), "export $name" );
}
ok( scalar @Math::RiceMath::Pauli::EXPORT_OK == 28, 'all 28 bindings exist' );

# These six expected results were emitted by one run of the Rust core.
my $reference = <<'NATIVE';
random_clifford|1|1,0,0,1|3
random_pauli|1|1,1|2
random_pauli_nonidentity|1|1,1|2
random_clifford|2|3,2,1,3,3,0,0,3|2
random_pauli|2|1,1|2
random_pauli_nonidentity|2|1,1|2
NATIVE
for my $row ( split /\n/x, $reference ) {
    my ( $name, $n, $bits, $signs ) = split /\|/x, $row;
    my $want
        = $name eq 'random_clifford'
        ? { n => $n, bits => [ split /,/x, $bits ], signs => [$signs] }
        : {
        n     => $n,
        x     => [ ( split /,/x, $bits )[0] ],
        z     => [ ( split /,/x, $bits )[1] ],
        phase => $signs
        };
    my $out = { map { $_ => ref $want->{$_} ? [ (0) x scalar @{ $want->{$_} } ] : $want->{$_} }
            keys %{$want} };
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
}
my $t = Math::RiceMath::Pauli::parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
my $p = { n => 1, x => [1], z => [0], phase => 0 };

# Given each module's invalid input, when called, then C detail survives.
for my $case (
    [ weight        => [ { %{$p}, phase => 4 } ],                      InvalidInput => 'p' ],
    [ apply_h       => [ $t, 1 ],                                      InvalidInput => 'q' ],
    [ parse_tableau => [ '?', [], [] ],                                Parse        => '' ],
    [ inverse       => [ $t, { %{$t}, n => 2, bits => [ (0) x 8 ] } ], SizeMismatch => 'out' ],
    [ conjugate     => [ $t, { %{$p}, n => 2 }, $p ],                  SizeMismatch => 'p' ],
    [ random_pauli_nonidentity => [ $p, sub { return 0; } ],           InvalidInput => 'rng' ],
    [ tableau_bits_len         => [0],                                 InvalidInput => 'n' ]
    )
{
    my ( $name, $args, $kind, $field ) = @{$case};
    my $e = dies( sub { Math::RiceMath::Pauli->can($name)->( @{$args} ) } );
    isa_ok( $e, ["Math::RiceMath::Pauli::Error::$kind"] );
    is( $e->field, $field, "$name field" );
    ok( $e->status, "$name status" );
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
    is( $e,     $original, 'original callback exception' );
    is( $calls, 1,         'no callback after failure' );
}
for my $name (@Math::RiceMath::Pauli::EXPORT_OK) {
    ok( $seen{$name} && $seen{$name} >= 2, "two valid cases for $name" );
}
open my $pod, '<', 'perl/lib/Math/RiceMath/Pauli.pm';
my $text = do { local $/ = undef; <$pod> };
close $pod;
for my $name (@Math::RiceMath::Pauli::EXPORT_OK) {
    like( $text, qr/=head2[ ]$name\(/x, "POD $name" );
}
done_testing();
1;
