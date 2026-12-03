package Math::RiceMath::Pauli;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
our $VERSION = '0.1.0';
our @EXPORT_OK;
my @table = map { [ split /\|/x ] } split /\n/x, <<'API';
words|rm_pauli_words|n|size_t|size_t
tableau_bits_len|rm_pauli_tableau_bits_len|n|size_t|size_t
tableau_signs_len|rm_pauli_tableau_signs_len|n|size_t|size_t
weight|rm_pauli_weight|p|P|size_t
support|rm_pauli_support|p|P|support
product|rm_pauli_product|a b out|P P P|mutate
symplectic_inner_product|rm_pauli_symplectic_inner_product|a b|P P|uint8
commutes|rm_pauli_commutes|a b|P P|sint32
is_symplectic|rm_pauli_is_symplectic|n bits|size_t A|sint32
conjugate|rm_pauli_conjugate|t p out|T P P|mutate
compose|rm_pauli_compose|first second out|T T T|mutate
inverse|rm_pauli_inverse|t out|T T|mutate
conjugate_inverse|rm_pauli_conjugate_inverse|t p out work|T P P A|mutate
random_clifford|rm_pauli_random_clifford|out rng|T R|mutate
random_pauli|rm_pauli_random_pauli|out rng|P R|mutate
random_pauli_nonidentity|rm_pauli_random_pauli_nonidentity|out rng|P R|mutate
apply_h|rm_pauli_apply_h|t q|T size_t|mutate
apply_s|rm_pauli_apply_s|t q|T size_t|mutate
apply_s_dag|rm_pauli_apply_s_dag|t q|T size_t|mutate
apply_x|rm_pauli_apply_x|t q|T size_t|mutate
apply_y|rm_pauli_apply_y|t q|T size_t|mutate
apply_z|rm_pauli_apply_z|t q|T size_t|mutate
apply_sqrt_x|rm_pauli_apply_sqrt_x|t q|T size_t|mutate
apply_sqrt_x_dag|rm_pauli_apply_sqrt_x_dag|t q|T size_t|mutate
apply_sqrt_y|rm_pauli_apply_sqrt_y|t q|T size_t|mutate
apply_sqrt_y_dag|rm_pauli_apply_sqrt_y_dag|t q|T size_t|mutate
parse_tableau|rm_pauli_parse_tableau|s bits signs|string size_t T size_t size_t|parse
write_tableau|rm_pauli_write_tableau|t w|T opaque size_t|size_t
parse_pauli|rm_pauli_parse_pauli|s x z|string size_t P size_t|parse
parse_pauli_sparse|rm_pauli_parse_pauli_sparse|s n x z|string size_t size_t P size_t|parse
parse_pauli_reversed|rm_pauli_parse_pauli_reversed|s x z|string size_t P size_t|parse
write_pauli|rm_pauli_write_pauli|p w|P opaque size_t|size_t
write_pauli_sparse|rm_pauli_write_pauli_sparse|p w|P opaque size_t|size_t
write_pauli_reversed|rm_pauli_write_pauli_reversed|p w|P opaque size_t|size_t
apply_cx|rm_pauli_apply_cx|t control target|T size_t size_t|mutate
apply_cz|rm_pauli_apply_cz|t a b|T size_t size_t|mutate
apply_swap|rm_pauli_apply_swap|t a b|T size_t size_t|mutate
apply_cy|rm_pauli_apply_cy|t control target|T size_t size_t|mutate
apply_iswap|rm_pauli_apply_iswap|t a b|T size_t size_t|mutate
apply_iswap_dag|rm_pauli_apply_iswap_dag|t a b|T size_t size_t|mutate
apply_sqrt_xx|rm_pauli_apply_sqrt_xx|t a b|T size_t size_t|mutate
apply_sqrt_xx_dag|rm_pauli_apply_sqrt_xx_dag|t a b|T size_t size_t|mutate
apply_sqrt_yy|rm_pauli_apply_sqrt_yy|t a b|T size_t size_t|mutate
apply_sqrt_yy_dag|rm_pauli_apply_sqrt_yy_dag|t a b|T size_t size_t|mutate
apply_sqrt_zz|rm_pauli_apply_sqrt_zz|t a b|T size_t size_t|mutate
apply_sqrt_zz_dag|rm_pauli_apply_sqrt_zz_dag|t a b|T size_t size_t|mutate
apply_gate|rm_pauli_apply_gate|t gate|T G|mutate
apply_circuit|rm_pauli_apply_circuit|t gates|T L|mutate
invert_circuit|rm_pauli_invert_circuit|n gates out|size_t L L|gates
cancel_inverse_pairs|rm_pauli_cancel_inverse_pairs|n gates|size_t L|count
propagate_pauli|rm_pauli_propagate_pauli|gates p|L P|mutate
propagate_pauli_back|rm_pauli_propagate_pauli_back|gates p|L P|mutate
synthesis_bound|rm_pauli_synthesis_bound|n|size_t|size_t
synthesize|rm_pauli_synthesize|t work gates|T T L|count
pauli_to_z_bound|rm_pauli_pauli_to_z_bound|n|size_t|size_t
pauli_to_z_circuit|rm_pauli_pauli_to_z_circuit|p gates|P L|target
API
{
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install public functions from the API table.
    no strict 'refs';
    for my $row (@table) {
        my ($name) = @{$row};
        push @EXPORT_OK, $name;
        *{$name} = sub {
            require Math::RiceMath::Pauli::FFI;
            return Math::RiceMath::Pauli::FFI::invoke( $row, @_ );
        };
    }
}
1;
__END__

=head1 NAME

Math::RiceMath::Pauli - Exact Pauli strings and Clifford tableaux

=head1 DESCRIPTION

Perl bindings for the RiceMath Pauli C library, using FFI::Platypus 2.x.
Pauli values are hash references {n, x => [words], z => [words], phase}.
Tableaux are {n, bits => [words], signs => [words]}; outputs are updated and returned, with C word counts.
Sizes and predicates return integers; support returns an array reference.
parse_tableau uses the supplied arrays; write_tableau returns text and stores it in optional scalar reference w. RNG code references return uint64.

=head1 FUNCTIONS

Signatures (Rust argument names):

C<words(n)> C<weight(p)> C<support(p)> C<product(a, b, out)> C<symplectic_inner_product(a, b)> C<commutes(a, b)> C<tableau_bits_len(n)> C<tableau_signs_len(n)> C<is_symplectic(n, bits)> C<conjugate(t, p, out)> C<compose(first, second, out)> C<inverse(t, out)> C<conjugate_inverse(t, p, out, work)> C<random_clifford(out, rng)> C<random_pauli(out, rng)> C<random_pauli_nonidentity(out, rng)> C<apply_h(t, q)> C<apply_s(t, q)> C<apply_s_dag(t, q)> C<apply_x(t, q)> C<apply_y(t, q)> C<apply_z(t, q)> C<apply_sqrt_x(t, q)> C<apply_sqrt_x_dag(t, q)> C<apply_sqrt_y(t, q)> C<apply_sqrt_y_dag(t, q)> C<parse_tableau(s, bits, signs)> C<write_tableau(t, w)>

C<parse_pauli(s, x, z)>

C<parse_pauli_sparse(s, n, x, z)>

C<parse_pauli_reversed(s, x, z)>

C<write_pauli(p, w)>

C<write_pauli_sparse(p, w)>

C<write_pauli_reversed(p, w)>

C<apply_cx(t, control, target)>

C<apply_cz(t, a, b)>

C<apply_swap(t, a, b)>

C<apply_cy(t, control, target)>

C<apply_iswap(t, a, b)>

C<apply_iswap_dag(t, a, b)>

C<apply_sqrt_xx(t, a, b)>

C<apply_sqrt_xx_dag(t, a, b)>

C<apply_sqrt_yy(t, a, b)>

C<apply_sqrt_yy_dag(t, a, b)>

C<apply_sqrt_zz(t, a, b)>

C<apply_sqrt_zz_dag(t, a, b)>

C<apply_gate(t, gate)>

C<apply_circuit(t, gates)>

C<invert_circuit(n, gates, out)>

C<cancel_inverse_pairs(n, gates)>

C<propagate_pauli(gates, p)>

C<propagate_pauli_back(gates, p)>

C<synthesis_bound(n)>

C<synthesize(t, work, gates)>

C<pauli_to_z_bound(n)>

C<pauli_to_z_circuit(p, gates)>

Parsers return a Pauli hash and fill caller x/z arrays, which must have equal capacity.
Writers return text and optionally set scalar reference w.
Gates are hash references {kind, a, b}; kind is the C gate code 0 through 8,
and omitted a/b default to zero. Gate arrays are array references; preallocate output
capacity with undef entries. invert_circuit fills and returns out.
cancel_inverse_pairs and synthesize return a count; only that prefix of gates is output.
synthesize also leaves identity in work. pauli_to_z_circuit returns [count, target].
The bound functions size caller gate arrays. Empty circuit arrays are accepted.

=head1 ERRORS

C failures throw Math::RiceMath::Pauli::Error subclasses with C detail fields.
Missing libraries throw LibraryNotFound naming the environment and default paths.
A callback exception is saved, further user callbacks are skipped, and the original
exception is rethrown unchanged after C returns.

=head1 LICENSE

MIT OR Apache-2.0. Copyright Kevin J. Rice.

=cut
