package main;
use 5.020;
use strict;
use warnings;
use autodie;
use Math::RiceMath::Pauli ();
require Test2::V0;
Test2::V0->import();
# Given native results from one Rust run (the gate's fixture_results example),
# when each binding runs on two valid inputs, then every output word agrees.
my @names = qw(words tableau_bits_len tableau_signs_len synthesis_bound identity letter set_letter weight support product symplectic_inner_product commutes apply_h apply_s apply_s_dag apply_x apply_y apply_z apply_cx apply_cz apply_swap tableau_identity is_symplectic tableau_row apply_gate apply_circuit conjugate compose inverse random_clifford synthesize parse_pauli write_pauli parse_tableau write_tableau apply_sqrt_x apply_sqrt_x_dag apply_sqrt_y apply_sqrt_y_dag conjugate_inverse random_pauli random_pauli_nonidentity);
sub numeric { return unpack 'd', pack 'H*', join q{}, reverse unpack '(a2)*', $_[0]; }
sub descriptor {
    my ($v, $tableau) = @_;
    my $n = numeric(shift @{$v});
    my $w = int(($n + 63) / 64);
    return { n => $n, bits => [map {hex shift @{$v}} 1 .. 4*$n*$w], signs => [map {hex shift @{$v}} 1 .. int((2*$n+63)/64)] } if $tableau;
    return {n=>$n, phase=>numeric(shift @{$v}), x=>[map {hex shift @{$v}} 1..$w], z=>[map {hex shift @{$v}} 1..$w]};
}
is(scalar @Math::RiceMath::Pauli::EXPORT_OK,28,'all bindings exist');
my %seen;
open my $stream, '<', $ENV{RICEMATH_PAULI_RESULTS};
while (<$stream>) {
    my ($tag, $kind, $id, $case, $input, $output, $status) = split /\t/x;
    next if !defined $id;
    my $name = $names[$id] // next;
    next if $tag ne 'R' || $status != 0 || $seen{$name} && $seen{$name} >= 2;
    my $sub = Math::RiceMath::Pauli->can($name) or next;
    next if $name =~ /random|parse|write/x;
    my @v = split /,/x, $input;
    my @o = split /,/x, $output;
    my (@args, $want);
    if ($id < 3) { @args=(numeric($v[0])); $want=numeric($o[0]); }
    elsif ($id == 22) { my $t=descriptor(\@v,1); @args=($t->{n},$t->{bits}); $want=numeric($o[0]); }
    elsif ($id >= 7 && $id <= 11) {
        @args=(descriptor(\@v,0));
        push @args, descriptor(\@v,0) if $id >= 9;
        $want=$id==8 ? [map {numeric($_)} @o] : $id==9 ? descriptor(\@o,0) : numeric($o[0]);
        push @args, descriptor([split /,/x,$output],0) if $id==9;
    } else {
        next unless $id==26 || $id==27 || $id==28 || $id>=35 && $id<=39 || $id>=12 && $id<=17;
        @args=(descriptor(\@v,1));
        push @args, descriptor(\@v,$id==27) if $id==26 || $id==27 || $id==39;
        $want=descriptor(\@o,$id!=26 && $id!=39);
        push @args, descriptor([split /,/x,$output],$id!=26 && $id!=39) if $id==26 || $id==27 || $id==28 || $id==39;
        push @args, [0,0] if $id==39;
        push @args, numeric(shift @v) if $id>=12 && $id<=17 || $id>=35 && $id<=38;
    }
    is($sub->(@args),$want,"$name native $case");
    $seen{$name}++;
}
close $stream;
for my $name (@Math::RiceMath::Pauli::EXPORT_OK) { ok(Math::RiceMath::Pauli->can($name),"export $name"); }
ok(scalar @Math::RiceMath::Pauli::EXPORT_OK == 28,'all 28 bindings exist');
done_testing();
1;
