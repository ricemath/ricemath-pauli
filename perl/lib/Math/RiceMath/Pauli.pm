package Math::RiceMath::Pauli;
use 5.020;
use strict;
use warnings;
use Exporter                   qw(import);
use Math::RiceMath::Pauli::FFI ();
our $VERSION = '0.1.0';
our @EXPORT_OK;
my @table = (
    [qw(words n size_t size_t)],
    [qw(tableau_bits_len n size_t size_t)],
    [qw(tableau_signs_len n size_t size_t)],
    [qw(weight p P size_t)],
    [qw(support p P support)],
    [ 'product',                  'a b out',          'P P P',    'mutate' ],
    [ 'symplectic_inner_product', 'a b',              'P P',      'uint8' ],
    [ 'commutes',                 'a b',              'P P',      'sint32' ],
    [ 'is_symplectic',            'n bits',           'size_t A', 'sint32' ],
    [ 'conjugate',                't p out',          'T P P',    'mutate' ],
    [ 'compose',                  'first second out', 'T T T',    'mutate' ],
    [ 'inverse',                  't out',            'T T',      'mutate' ],
    [ 'conjugate_inverse',        't p out work',     'T P P A',  'mutate' ],
    (   map { [ $_, 'out rng', /clifford/x ? 'T R' : 'P R', 'mutate' ] }
            qw(random_clifford random_pauli random_pauli_nonidentity)
    ),
    (   map { [ "apply_$_", 't q', 'T size_t', 'mutate' ] }
            qw(h s s_dag x y z sqrt_x sqrt_x_dag sqrt_y sqrt_y_dag)
    ),
    [ 'parse_tableau', 's bits signs', 'string size_t T size_t size_t', 'parse' ],
    [ 'write_tableau', 't w',          'T opaque size_t',               'size_t' ],
);
{
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install public functions from the API table.
    no strict 'refs';
    for my $row (@table) {
        my ( $name, $names, $types, $result ) = @{$row};
        push @EXPORT_OK, $name;
        *{$name} = sub {
            return Math::RiceMath::Pauli::FFI::invoke( $name, $names, $types, $result, @_ );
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

The exported function signatures are:

    words(n)
    weight(p)
    support(p)
    product(a, b, out)
    symplectic_inner_product(a, b)
    commutes(a, b)
    tableau_bits_len(n)
    tableau_signs_len(n)
    is_symplectic(n, bits)
    conjugate(t, p, out)
    compose(first, second, out)
    inverse(t, out)
    conjugate_inverse(t, p, out, work)
    random_clifford(out, rng)
    random_pauli(out, rng)
    random_pauli_nonidentity(out, rng)
    apply_h(t, q)
    apply_s(t, q)
    apply_s_dag(t, q)
    apply_x(t, q)
    apply_y(t, q)
    apply_z(t, q)
    apply_sqrt_x(t, q)
    apply_sqrt_x_dag(t, q)
    apply_sqrt_y(t, q)
    apply_sqrt_y_dag(t, q)
    parse_tableau(s, bits, signs)
    write_tableau(t, w)

=head1 ERRORS

C failures throw Math::RiceMath::Pauli::Error subclasses with C detail fields.
Missing libraries throw LibraryNotFound naming the environment and default paths.
A callback exception is saved, further user callbacks are skipped, and the original
exception is rethrown unchanged after C returns.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
