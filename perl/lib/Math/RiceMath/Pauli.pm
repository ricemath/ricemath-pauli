package Math::RiceMath::Pauli;
use 5.020;
use strict;
use warnings;
use Exporter                   qw(import);
use Math::RiceMath::Pauli::FFI ();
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
API
{
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install public functions from the API table.
    no strict 'refs';
    for my $row (@table) {
        my ( $name, $c_name, $names, $types, $result ) = @{$row};
        push @EXPORT_OK, $name;
        *{$name} = sub {
            return Math::RiceMath::Pauli::FFI::invoke( $name, $c_name, $names, $types, $result,
                @_ );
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
Tableaux are {n, bits => [words], signs => [words]}. Output hashes and their
arrays are updated in place and returned. Storage must have the C word counts.
Sizes and predicates return integers; support returns an array reference.
parse_tableau returns a tableau using the supplied arrays. write_tableau returns
text and stores it in the optional scalar reference w. RNGs are code references returning uint64.

=head1 FUNCTIONS

Signatures (Rust argument names):

C<words(n)> C<weight(p)> C<support(p)> C<product(a, b, out)> C<symplectic_inner_product(a, b)>
C<commutes(a, b)> C<tableau_bits_len(n)> C<tableau_signs_len(n)> C<is_symplectic(n, bits)> C<conjugate(t, p, out)>
C<compose(first, second, out)> C<inverse(t, out)> C<conjugate_inverse(t, p, out, work)> C<random_clifford(out, rng)> C<random_pauli(out, rng)>
C<random_pauli_nonidentity(out, rng)> C<apply_h(t, q)> C<apply_s(t, q)> C<apply_s_dag(t, q)> C<apply_x(t, q)>
C<apply_y(t, q)> C<apply_z(t, q)> C<apply_sqrt_x(t, q)> C<apply_sqrt_x_dag(t, q)> C<apply_sqrt_y(t, q)>
C<apply_sqrt_y_dag(t, q)> C<parse_tableau(s, bits, signs)> C<write_tableau(t, w)>

=head1 ERRORS

C failures throw Math::RiceMath::Pauli::Error subclasses with C detail fields.
Missing libraries throw LibraryNotFound naming the environment and default paths.
A callback exception is saved, further user callbacks are skipped, and the original
exception is rethrown unchanged after C returns.

=head1 LICENSE

MIT OR Apache-2.0. Copyright Kevin J. Rice.

=cut
