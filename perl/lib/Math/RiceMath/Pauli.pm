package Math::RiceMath::Pauli;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
our $VERSION = 'v0.1.1';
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
invert_circuit|rm_pauli_invert_circuit|n gates out|size_t L B|gates
cancel_inverse_pairs|rm_pauli_cancel_inverse_pairs|n gates|size_t B|count
propagate_pauli|rm_pauli_propagate_pauli|gates p|L P|mutate
propagate_pauli_back|rm_pauli_propagate_pauli_back|gates p|L P|mutate
synthesis_bound|rm_pauli_synthesis_bound|n|size_t|size_t
synthesize|rm_pauli_synthesize|t work gates|T T B|count
pauli_to_z_bound|rm_pauli_pauli_to_z_bound|n|size_t|size_t
pauli_to_z_circuit|rm_pauli_pauli_to_z_circuit|p gates|P B|target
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

Math::RiceMath::Pauli - Exact Pauli strings, Clifford tableaux and circuits

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Pauli qw(parse_pauli weight write_pauli);
    my $p = parse_pauli( '+XZI', [0], [0] );
    print write_pauli($p), "\n";
    print weight($p), "\n";

This program prints:

    +XZI
    2

=head1 DESCRIPTION

This library multiplies Pauli strings and tests their commutation.
It applies Clifford gates and circuits to tableaux and Pauli strings.
It composes, inverts, synthesizes and samples Clifford operations.
The results use exact integer words and phases.
The module calls the verified Rust core through the C shared library
C<ricemath-pauli-capi> via L<FFI::Platypus>.
Prebuilt libraries are at L<https://github.com/ricemath/ricemath-pauli/releases>.
Set C<RICEMATH_PAULI_LIB> to use a specific shared library file.

=head1 INSTALLATION

Use Perl 5.20 or later with L<FFI::Platypus> 2.00 or later.
Use a 64-bit Perl build for unsigned 64-bit words.
Install the prebuilt C shared library from
L<https://github.com/ricemath/ricemath-pauli/releases>.
Alternatively, set C<RICEMATH_PAULI_LIB> to the full path of that library.
Then install the Perl module:

    cpanm Math::RiceMath::Pauli

The Perl distribution does not include the native C library.
See L<https://github.com/ricemath/ricemath-pauli/blob/HEAD/docs/perl.md>
for the source build steps.

=head1 EXPORTS

Nothing is exported by default.
C<@Math::RiceMath::Pauli::EXPORT_OK> lists the functions available for import.
Request each function that you need:

    use Math::RiceMath::Pauli qw(parse_pauli write_pauli);

=head1 FUNCTIONS

Arguments are positional. A quantum value has C<n> from 1 to 16384.
A qubit index is an integer from 0 to C<n - 1>.
A word is an unsigned 64-bit integer. Qubit 0 is the lowest bit.
Normal Pauli text has an optional phase and uppercase letters I, X, Y and Z.
Phases are C<+>, C<->, C<+i>, C<-i> or C<i>. No phase means C<+>.
Normal text puts qubit 0 first. Reversed text puts it last.
Sparse text names nonidentity letters and indices, as in C<-iX0*Y64>.
Tableau text has C<2n> comma-separated rows of the same length.
Each row has a real sign and C<n> letters.
A Pauli is a hash reference C<{n =E<gt> ..., x =E<gt> [...], z =E<gt> [...], phase =E<gt> ...}>.
Each of C<x> and C<z> has exactly C<words(n)> words with unused bits clear.
The phase is the exponent of C<i>, from 0 through 3. Bits C<(1,1)> mean Y.
A tableau is a hash reference C<{n =E<gt> ..., bits =E<gt> [...], signs =E<gt> [...]}>.
Its arrays have C<tableau_bits_len(n)> and C<tableau_signs_len(n)> words.
These sizes are C<4 * n * words(n)> and C<words(2 * n)>.
Rows hold X generator images first, then Z generator images.
Signs are separate bits. The rows must form a symplectic basis.
A gate is C<{kind =E<gt> ..., a =E<gt> ..., b =E<gt> ...}>.
Kinds 0 through 8 are H, S, S adjoint, X, Y, Z, CX, CZ and SWAP.
Omitted indices are 0. A gate list is an array reference in time order.
Empty circuits are accepted. Output gate arrays start with C<undef> entries.
Only the returned count of output gates is valid.
Do not share storage between distinct input and output arguments.
C<rng> is a code reference that returns independent uniform unsigned 64-bit words.

The example calls below use valid Pauli hashes C<$p>, C<$a> and C<$b>,
valid tableaux C<$t>, C<$first> and C<$second>, and separate output storage.
Create these with the parsers, as in the SYNOPSIS.
C<$work> is separate scratch storage of the type stated in the function note.
C<$gates> is a gate array and C<$rng> is a random source as defined above.
All functions can fail while loading the native library.
Record arguments with wrong array lengths throw C<SizeMismatch>.
Invalid Pauli records can throw C<InvalidInput>.
Invalid tableau rows can throw C<NotSymplectic>.
The other errors below are core errors for the stated input types.
See L</ERRORS> for the full exception names and details.

=head2 words

Gives C<ceil(n / 64)>, the number of 64-bit blocks for C<n> bits. Call: C<words( $n )>. Inputs: C<$n> (integer): Number of qubits. 0 or more. Returns: Integer, in 64-bit words. Errors: No core error for valid inputs. Example: C<print words(130), "\n";>.

=head2 tableau_bits_len

Tells you how long the C<bits> storage of a tableau must be. Call: C<tableau_bits_len( $n )>. Inputs: C<$n> (integer): Number of qubits. 1 to 16384. Returns: Integer, in 64-bit words. Errors: Throws when C<n> is 0 or more than 16384 (InvalidInput C<n>). Example: C<print tableau_bits_len(3), "\n";>.

=head2 tableau_signs_len

Tells you how long the C<signs> storage of a tableau must be. There is one sign for each of the C<2n> rows. Call: C<tableau_signs_len( $n )>. Inputs: C<$n> (integer): Number of qubits. 1 to 16384. Returns: Integer, in 64-bit words. Errors: Throws when C<n> is 0 or more than 16384 (InvalidInput C<n>). Example: C<print tableau_signs_len(3), "\n";>.

=head2 is_symplectic

Tells you if the bits of a table can come from a real Clifford operation. Call: C<is_symplectic( $n, $bits )>. Inputs: C<$n> (integer): Number of qubits. 1 to 16384. C<$bits> (array reference): The tableau bits, or storage for them. C<tableau_bits_len(n)> words; no bit at or above C<n>. Returns: Integer, 1 when the rows obey the symplectic rule, else 0. Errors: Throws InvalidInput for an invalid n or set padding bits. Throws SizeMismatch for a wrong bits length. Example: C<print is_symplectic( 1, $t-E<gt>{bits} ), "\n";>.

=head2 synthesis_bound

Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit of C<(5 * n * n + 7 * n) / 2>. Call: C<synthesis_bound( $n )>. Inputs: C<$n> (integer): Number of qubits. 1 to 16384. Returns: Integer, in gates. Errors: Throws when C<n> is 0 or more than 16384 (InvalidInput C<n>). Example: C<print synthesis_bound(3), "\n";>.

=head2 pauli_to_z_bound

Tells you the largest number of gates needed to turn a nonidentity Pauli string into one Z letter. Call: C<pauli_to_z_bound( $n )>. Inputs: C<$n> (integer): Number of qubits. 1 to 16384. Returns: Integer, in gates. Errors: Throws when C<n> is 0 or more than 16384 (InvalidInput, field C<n>). Example: C<print pauli_to_z_bound(3), "\n";>.

=head2 weight

Tells you how many qubits a Pauli string changes. Call: C<weight( $p )>. Inputs: C<$p> (hash reference): A Pauli string C<{n, x, z, phase}>. C<n> from 1 to 16384. Returns: Integer, in qubits. Errors: No core error for valid inputs. Example: C<print weight($p), "\n";>.

=head2 support

Gives you the list of qubits that a Pauli string changes. Call: C<support( $p )>. Inputs: C<$p> (hash reference): A Pauli string C<{n, x, z, phase}>. C<n> from 1 to 16384. Returns: Array reference of qubit indexes, ascending. Errors: No core error for valid inputs. Example: C<print join( q{ }, @{ support($p) } ), "\n";>.

=head2 product

Multiplies two Pauli strings and gives the exact phase of the result. Call: C<product( $a, $b, $out )>. Inputs: C<$a> (hash reference): A Pauli string. Same C<n> as C<b>. C<$b> (hash reference): A Pauli string. Same C<n> as C<a>. C<$out> (hash reference): Storage for the result. Do not share it with an input. Same C<n> as the inputs. Returns: The updated C<$out> Pauli hash reference. Errors: Throws when C<b> or C<out> has a different number of qubits than C<a> (SizeMismatch). Example: C<product( $a, $b, $out );>.

=head2 commutes

Tells you if two Pauli strings can swap places without a sign change. Call: C<commutes( $a, $b )>. Inputs: C<$a> (hash reference): A Pauli string. Same C<n> as C<b>. C<$b> (hash reference): A Pauli string. Same C<n> as C<a>. Returns: Integer, 1 when the strings commute, else 0. Errors: Throws when C<b> has a different number of qubits than C<a> (SizeMismatch). Example: C<print commutes( $a, $b ), "\n";>.

=head2 symplectic_inner_product

Gives 0 when two Pauli strings commute and 1 when they anticommute. Call: C<symplectic_inner_product( $a, $b )>. Inputs: C<$a> (hash reference): A Pauli string. Same C<n> as C<b>. C<$b> (hash reference): A Pauli string. Same C<n> as C<a>. Returns: Integer, the bit 0 or 1. It is 0 when the strings commute. Errors: Throws when C<b> has a different number of qubits than C<a> (SizeMismatch). Example: C<print symplectic_inner_product( $a, $b ), "\n";>.

=head2 parse_pauli

Reads a Pauli string from text such as C<-XZI>. Call: C<parse_pauli( $s, $x, $z )>. Inputs: C<$s> (string): ASCII text in the form described above. C<$x> (array reference): Storage for the C<x> bits. C<words(n)> words each, equal length. C<$z> (array reference): Storage for the C<z> bits. C<words(n)> words each, equal length. Returns: Hash reference C<{n, x, z, phase}>. C<n> is the qubit count, C<x> and C<z> are your arrays, and C<phase> is 0 to 3 (the exponent of C<i>). Errors: Throws when the text has a bad byte or no letter (Parse, with the byte offset in index), it has more than 16384 letters (InvalidInput C<n>), or the storage is too short (BufferTooSmall); nothing is written. Unequal x and z lengths throw SizeMismatch. Example: C<my $p = parse_pauli( '-iXYZ', [0], [0] );>.

=head2 write_pauli

Writes a Pauli string as text, such as C<+iXYZI>. Call: C<write_pauli( $p, $w )>. Inputs: C<$p> (hash reference): A Pauli string C<{n, x, z, phase}>. C<n> from 1 to 16384. C<$w> (scalar reference (optional)): A scalar that also receives the text. Optional. Returns: String. A scalar reference C<w> also receives it. Errors: The binding supplies the text buffer. Invalid records can throw InvalidInput or SizeMismatch. Example: C<print write_pauli($p), "\n";>.

=head2 parse_pauli_sparse

Reads a Pauli string from sparse text such as C<-iX0*Y64>. Sparse text lists only the qubits that are not C<I>. Call: C<parse_pauli_sparse( $s, $n, $x, $z )>. Inputs: C<$s> (string): ASCII text in the form described above. C<$n> (integer): Number of qubits of the string. 1 to 16384. C<$x> (array reference): Storage for the C<x> bits. C<words(n)> words each, equal length. C<$z> (array reference): Storage for the C<z> bits. C<words(n)> words each, equal length. Returns: Hash reference C<{n, x, z, phase}>, as for C<parse_pauli>. Errors: Throws when the text is bad (Parse, with the byte offset in C<index>), C<n> is out of range (InvalidInput), or the storage is too short (BufferTooSmall). Unequal x and z lengths throw SizeMismatch. Example: C<my $p = parse_pauli_sparse( '-iX0*Y64', 65, [ 0, 0 ], [ 0, 0 ] );>.

=head2 write_pauli_sparse

Writes a Pauli string as sparse text such as C<+iX0*Z2>. Call: C<write_pauli_sparse( $p, $w )>. Inputs: C<$p> (hash reference): A Pauli string C<{n, x, z, phase}>. C<n> from 1 to 16384. C<$w> (scalar reference (optional)): A scalar that also receives the text. Optional. Returns: String. A scalar reference C<w> also receives it. Errors: The binding supplies the text buffer. Invalid records can throw InvalidInput or SizeMismatch. Example: C<print write_pauli_sparse($p), "\n";>.

=head2 parse_pauli_reversed

Reads a Pauli string from text with qubit 0 last, such as C<-XZI>. Call: C<parse_pauli_reversed( $s, $x, $z )>. Inputs: C<$s> (string): ASCII text in the form described above. C<$x> (array reference): Storage for the C<x> bits. C<words(n)> words each, equal length. C<$z> (array reference): Storage for the C<z> bits. C<words(n)> words each, equal length. Returns: Hash reference C<{n, x, z, phase}>, as for C<parse_pauli>. Errors: Throws when the text is bad (Parse), has more than 16384 letters (InvalidInput), or the storage is too short (BufferTooSmall). Unequal x and z lengths throw SizeMismatch. Example: C<my $p = parse_pauli_reversed( '-XZI', [0], [0] );>.

=head2 write_pauli_reversed

Writes a Pauli string with qubit 0 last, such as C<-IZX>. Call: C<write_pauli_reversed( $p, $w )>. Inputs: C<$p> (hash reference): A Pauli string C<{n, x, z, phase}>. C<n> from 1 to 16384. C<$w> (scalar reference (optional)): A scalar that also receives the text. Optional. Returns: String. A scalar reference C<w> also receives it. Errors: The binding supplies the text buffer. Invalid records can throw InvalidInput or SizeMismatch. Example: C<print write_pauli_reversed($p), "\n";>.

=head2 parse_tableau

Reads a Clifford operation from text such as C<+Z,+X>. Call: C<parse_tableau( $s, $bits, $signs )>. Inputs: C<$s> (string): ASCII text in the form described above. C<$bits> (array reference): The tableau bits, or storage for them. C<tableau_bits_len(n)> words. C<$signs> (array reference): Storage for the tableau signs. C<tableau_signs_len(n)> words. Returns: Hash reference C<{n, bits, signs}>. C<bits> and C<signs> are your arrays. Errors: Throws when the text is bad (Parse, with the byte offset in index), C<n> is above 16384 (InvalidInput), the storage is too short (BufferTooSmall), or the rows are not symplectic. Nonsymplectic rows throw NotSymplectic after the arrays have been written. Example: C<my $t = parse_tableau( '+Z,+X', [ 0, 0, 0, 0 ], [0] );>.

=head2 write_tableau

Writes a tableau as text. Call: C<write_tableau( $t, $w )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$w> (scalar reference (optional)): A scalar that also receives the text. Optional. Returns: String, the rows with commas between them. A scalar reference C<w> also receives it. Errors: The binding supplies the text buffer. Invalid records can throw InvalidInput or SizeMismatch. Example: C<print write_tableau($t), "\n";>.

=head2 apply_h

Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of C<X> and C<Z> on one qubit. Call: C<apply_h( $t, $q )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$q> (integer): The qubit that the gate acts on. 0 to C<n - 1>. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau. Example: C<apply_h( $t, 0 );>.

=head2 apply_s

Adds the phase gate S to a tableau. It turns C<X> into C<Y> on one qubit. Call: C<apply_s( $t, $q )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$q> (integer): The qubit that the gate acts on. 0 to C<n - 1>. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau. Example: C<apply_s( $t, 0 );>.

=head2 apply_s_dag

Adds the gate that undoes S. Call: C<apply_s_dag( $t, $q )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$q> (integer): The qubit that the gate acts on. 0 to C<n - 1>. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau. Example: C<apply_s_dag( $t, 0 );>.

=head2 apply_x

Adds the Pauli C<X> gate, the bit flip, to a tableau. Call: C<apply_x( $t, $q )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$q> (integer): The qubit that the gate acts on. 0 to C<n - 1>. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau. Example: C<apply_x( $t, 0 );>.

=head2 apply_y

Adds the Pauli C<Y> gate to a tableau. Call: C<apply_y( $t, $q )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$q> (integer): The qubit that the gate acts on. 0 to C<n - 1>. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau. Example: C<apply_y( $t, 0 );>.

=head2 apply_z

Adds the Pauli C<Z> gate, the phase flip, to a tableau. Call: C<apply_z( $t, $q )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$q> (integer): The qubit that the gate acts on. 0 to C<n - 1>. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau. Example: C<apply_z( $t, 0 );>.

=head2 apply_sqrt_x

Adds the square root of X gate to a tableau. Two of these gates in a row make an X gate. Call: C<apply_sqrt_x( $t, $q )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$q> (integer): The qubit that the gate acts on. 0 to C<n - 1>. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau. Example: C<apply_sqrt_x( $t, 0 );>.

=head2 apply_sqrt_x_dag

Adds the inverse of the square root of X gate. It undoes C<apply_sqrt_x>. Call: C<apply_sqrt_x_dag( $t, $q )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$q> (integer): The qubit that the gate acts on. 0 to C<n - 1>. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau. Example: C<apply_sqrt_x_dag( $t, 0 );>.

=head2 apply_sqrt_y

Adds the square root of Y gate to a tableau. Two of these gates in a row make a Y gate. Call: C<apply_sqrt_y( $t, $q )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$q> (integer): The qubit that the gate acts on. 0 to C<n - 1>. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau. Example: C<apply_sqrt_y( $t, 0 );>.

=head2 apply_sqrt_y_dag

Adds the inverse of the square root of Y gate. It undoes C<apply_sqrt_y>. Call: C<apply_sqrt_y_dag( $t, $q )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$q> (integer): The qubit that the gate acts on. 0 to C<n - 1>. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau. Example: C<apply_sqrt_y_dag( $t, 0 );>.

=head2 apply_cx

Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set. Call: C<apply_cx( $t, $control, $target )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$control> (integer): The control qubit. 0 to C<n - 1>; C<control> and C<target> differ. C<$target> (integer): The target qubit. 0 to C<n - 1>; C<control> and C<target> differ. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau or two equal indices. Example: C<apply_cx( $t, 0, 1 );>.

=head2 apply_cz

Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter. Call: C<apply_cz( $t, $a, $b )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$a> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. C<$b> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau or two equal indices. Example: C<apply_cz( $t, 0, 1 );>.

=head2 apply_swap

Adds a swap of two qubits. Call: C<apply_swap( $t, $a, $b )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$a> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. C<$b> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau or two equal indices. Example: C<apply_swap( $t, 0, 1 );>.

=head2 apply_cy

Adds the controlled-Y gate. It applies Y to the target qubit when the control qubit is set. Call: C<apply_cy( $t, $control, $target )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$control> (integer): The control qubit. 0 to C<n - 1>; C<control> and C<target> differ. C<$target> (integer): The target qubit. 0 to C<n - 1>; C<control> and C<target> differ. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau or two equal indices. Example: C<apply_cy( $t, 0, 1 );>.

=head2 apply_iswap

Adds the iSWAP gate. It swaps two qubits and adds a phase of C<i> when the two differ. Call: C<apply_iswap( $t, $a, $b )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$a> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. C<$b> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau or two equal indices. Example: C<apply_iswap( $t, 0, 1 );>.

=head2 apply_iswap_dag

Adds the inverse of the iSWAP gate. It undoes C<apply_iswap>. Call: C<apply_iswap_dag( $t, $a, $b )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$a> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. C<$b> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau or two equal indices. Example: C<apply_iswap_dag( $t, 0, 1 );>.

=head2 apply_sqrt_xx

Adds the square root of the XX gate to a tableau. Two of these gates in a row make a XX gate. Call: C<apply_sqrt_xx( $t, $a, $b )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$a> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. C<$b> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau or two equal indices. Example: C<apply_sqrt_xx( $t, 0, 1 );>.

=head2 apply_sqrt_xx_dag

Adds the inverse of the square root of the XX gate. It undoes C<apply_sqrt_xx>. Call: C<apply_sqrt_xx_dag( $t, $a, $b )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$a> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. C<$b> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau or two equal indices. Example: C<apply_sqrt_xx_dag( $t, 0, 1 );>.

=head2 apply_sqrt_yy

Adds the square root of the YY gate to a tableau. Two of these gates in a row make a YY gate. Call: C<apply_sqrt_yy( $t, $a, $b )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$a> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. C<$b> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau or two equal indices. Example: C<apply_sqrt_yy( $t, 0, 1 );>.

=head2 apply_sqrt_yy_dag

Adds the inverse of the square root of the YY gate. It undoes C<apply_sqrt_yy>. Call: C<apply_sqrt_yy_dag( $t, $a, $b )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$a> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. C<$b> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau or two equal indices. Example: C<apply_sqrt_yy_dag( $t, 0, 1 );>.

=head2 apply_sqrt_zz

Adds the square root of the ZZ gate to a tableau. Two of these gates in a row make a ZZ gate. Call: C<apply_sqrt_zz( $t, $a, $b )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$a> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. C<$b> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau or two equal indices. Example: C<apply_sqrt_zz( $t, 0, 1 );>.

=head2 apply_sqrt_zz_dag

Adds the inverse of the square root of the ZZ gate. It undoes C<apply_sqrt_zz>. Call: C<apply_sqrt_zz_dag( $t, $a, $b )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$a> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. C<$b> (integer): A qubit that the gate acts on. 0 to C<n - 1>; C<a> and C<b> differ. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for an index outside the tableau or two equal indices. Example: C<apply_sqrt_zz_dag( $t, 0, 1 );>.

=head2 apply_gate

Adds one gate of any kind to a tableau. Call: C<apply_gate( $t, $gate )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$gate> (hash reference): A gate C<{kind, a, b}>. C<kind> 0 to 8; qubit indexes below C<n>. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for a bad gate kind, an index outside the tableau, or equal indices in a two-qubit gate. Example: C<apply_gate( $t, { kind =E<gt> 0, a =E<gt> 0 } );>.

=head2 apply_circuit

Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing. Call: C<apply_circuit( $t, $gates )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$gates> (array reference): A list of gates. Qubit indexes below C<n>. Returns: The updated tableau hash reference C<$t>. Its C<bits> and C<signs> change. Errors: Throws InvalidInput for a bad gate kind, an index outside the tableau, or equal indices in a two-qubit gate. Example: C<apply_circuit( $t, [ { kind =E<gt> 0, a =E<gt> 0 }, { kind =E<gt> 6, a =E<gt> 0, b =E<gt> 1 } ] );>.

=head2 invert_circuit

Gives you the circuit that undoes a list of gates. Call: C<invert_circuit( $n, $gates, $out )>. Inputs: C<$n> (integer): Number of qubits. 1 to 16384. C<$gates> (array reference): A list of gates. Qubit indexes below C<n>. C<$out> (array reference): Storage for the inverse gates: one C<undef> entry for each gate. At least one slot per input gate. Returns: The C<out> array reference, with the inverse gates. Each gate is a hash reference C<{kind, a, b}>. Errors: Throws when a gate is not valid (InvalidInput), or C<out> has too few entries (BufferTooSmall). Example: C<invert_circuit( 2, $gates, $out );>.

=head2 cancel_inverse_pairs

Removes adjacent gates that undo each other. It can find more pairs after a removal. Call: C<cancel_inverse_pairs( $n, $gates )>. Inputs: C<$n> (integer): Number of qubits. 1 to 16384. C<$gates> (array reference): A list of gates. Qubit indexes below C<n>. Returns: Integer, the number of gates that remain at the start of C<gates>. Errors: Throws when a gate is not valid (InvalidInput). Example: C<my $count = cancel_inverse_pairs( 1, $gates );>.

=head2 propagate_pauli

Follows a Pauli string forward through a circuit. Call: C<propagate_pauli( $gates, $p )>. Inputs: C<$gates> (array reference): A list of gates. Qubit indexes below C<n>. C<$p> (hash reference): The Pauli string. It is changed in place. C<n> from 1 to 16384. Returns: The updated C<$p> Pauli hash reference. Errors: Throws when a gate is not valid or the qubit count differs (InvalidInput or SizeMismatch). Example: C<propagate_pauli( [ { kind =E<gt> 0, a =E<gt> 0 } ], $p );>.

=head2 propagate_pauli_back

Follows a Pauli string backward through a circuit. Call: C<propagate_pauli_back( $gates, $p )>. Inputs: C<$gates> (array reference): A list of gates. Qubit indexes below C<n>. C<$p> (hash reference): The Pauli string. It is changed in place. C<n> from 1 to 16384. Returns: The updated C<$p> Pauli hash reference. Errors: Throws when a gate is not valid or the qubit count differs (InvalidInput or SizeMismatch). Example: C<propagate_pauli_back( [ { kind =E<gt> 0, a =E<gt> 0 } ], $p );>.

=head2 synthesize

Builds a circuit of gates for a Clifford operation that you have as a tableau. Call: C<synthesize( $t, $work, $gates )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$work> (hash reference): A scratch tableau with the same C<n>. It ends as the identity. Same C<n> as C<t>. C<$gates> (array reference): Output list: C<undef> entries that receive gates. At least C<synthesis_bound(n)> entries. Returns: Integer, the number of gates written to the start of C<gates>. Errors: Throws when C<work> has a different number of qubits than C<t> (SizeMismatch), or C<gates> is too short (BufferTooSmall); nothing is written. Example: C<my $count = synthesize( $t, $work, $out );>.

=head2 pauli_to_z_circuit

Builds gates that turn a nonidentity Pauli string into one positive Z letter. Call: C<pauli_to_z_circuit( $p, $gates )>. Inputs: C<$p> (hash reference): A Pauli string C<{n, x, z, phase}>. C<n> from 1 to 16384. C<$gates> (array reference): Output list: C<undef> entries that receive gates. At least C<pauli_to_z_bound(n)> entries. Returns: Array reference C<[count, target]>: C<count> is the number of gates written, and C<target> is the qubit index that holds the C<Z>. Errors: Throws when C<p> is the identity or has an imaginary phase (InvalidInput), or C<gates> is too short (BufferTooSmall). Example: C<my ( $count, $target ) = @{ pauli_to_z_circuit( $p, $out ) };>.

=head2 conjugate

Tells you what a Clifford operation does to a Pauli string. Call: C<conjugate( $t, $p, $out )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$p> (hash reference): A Pauli string C<{n, x, z, phase}>. C<n> from 1 to 16384. C<$out> (hash reference): Storage for the result. Do not share it with an input. Same C<n> as the inputs. Returns: The updated C<$out> Pauli hash reference. Errors: Throws when C<p> or C<out> has a different number of qubits than C<t> (SizeMismatch); C<out> does not change. Example: C<conjugate( $t, $p, $out );>.

=head2 compose

Joins two Clifford operations into one. The first runs before the second. Call: C<compose( $first, $second, $out )>. Inputs: C<$first> (hash reference): A tableau. It runs first. Same C<n> as C<second>. C<$second> (hash reference): A tableau. It runs second. Same C<n> as C<first>. C<$out> (hash reference): Storage for the result. Do not share it with an input. Same C<n> as the inputs. Returns: The updated C<$out> tableau hash reference. Errors: Throws when C<second> or C<out> has a different number of qubits than C<first> (SizeMismatch); C<out> does not change. Example: C<compose( $first, $second, $out );>.

=head2 inverse

Gives the operation that undoes a Clifford operation. Call: C<inverse( $t, $out )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$out> (hash reference): Storage for the result. Do not share it with an input. Same C<n> as the inputs. Returns: The updated C<$out> tableau hash reference. Errors: Throws when C<out> has a different number of qubits than C<t> (SizeMismatch); C<out> does not change. Example: C<inverse( $t, $out );>.

=head2 conjugate_inverse

Tells you how a Pauli string changes when you undo a Clifford operation. Call: C<conjugate_inverse( $t, $p, $out, $work )>. Inputs: C<$t> (hash reference): A tableau C<{n, bits, signs}>. C<n> from 1 to 16384. C<$p> (hash reference): A Pauli string C<{n, x, z, phase}>. C<n> from 1 to 16384. C<$out> (hash reference): Storage for the result. Do not share it with an input. Same C<n> as the inputs. C<$work> (array reference): Scratch words. At least C<2 * words(n)> words. Returns: The updated C<$out> Pauli hash reference. Errors: Throws when C<p> or C<out> has a different number of qubits than C<t> (SizeMismatch), or C<work> is too short (BufferTooSmall). Example: C<conjugate_inverse( $t, $p, $out, [ 0, 0 ] );>.

=head2 random_clifford

Makes a random Clifford operation, where each possible operation is equally likely. Call: C<random_clifford( $out, $rng )>. Inputs: C<$out> (hash reference): Output tableau. n from 1 to 16384. C<$rng> (code reference): Returns independent uniform unsigned 64-bit words. Returns: The updated C<$out> tableau hash reference. Errors: Throws when a row is still invalid after 1000 draws (InvalidInput C<rng>); then C<out> is the identity. A good random source almost never does this. Example: C<random_clifford( $out, $rng );>.

=head2 random_pauli

Makes a random Pauli string with a real sign. Each string, including the identity, is equally likely. Call: C<random_pauli( $out, $rng )>. Inputs: C<$out> (hash reference): Output Pauli. n from 1 to 16384. C<$rng> (code reference): Returns independent uniform unsigned 64-bit words. Returns: The updated C<$out> Pauli hash reference. Errors: Throws when C<out> is not valid (InvalidInput or SizeMismatch). An exception from C<rng> passes through unchanged. Example: C<random_pauli( $out, $rng );>.

=head2 random_pauli_nonidentity

Makes a random Pauli string with a real sign and at least one letter other than I. Call: C<random_pauli_nonidentity( $out, $rng )>. Inputs: C<$out> (hash reference): Output Pauli. n from 1 to 16384. C<$rng> (code reference): Returns independent uniform unsigned 64-bit words. Returns: The updated C<$out> Pauli hash reference. Errors: Throws when C<out> is not valid (InvalidInput or SizeMismatch). An exception from C<rng> passes through unchanged. After 1000 identity draws it throws InvalidInput and leaves the identity. Example: C<random_pauli_nonidentity( $out, $rng );>.

=head1 ERRORS

C failures throw subclasses of L<Math::RiceMath::Pauli::Error>. The names below have the prefix C<Math::RiceMath::Pauli::Error::>.

=over 4

=item C<InvalidInput> (kind 1)

An argument is out of range, padding is set, a gate is invalid, or a random source exceeds its draw limit.

=item C<SizeMismatch> (kind 2)

Qubit counts differ or a word array has the wrong length.

=item C<NotSymplectic> (kind 3)

Tableau rows do not form a symplectic basis. C<is_symplectic> instead returns 0 for such rows.

=item C<Parse> (kind 4)

Text is invalid. C<index> is the byte offset.

=item C<BufferTooSmall> (kind 5)

Caller storage has too few entries.

=item C<NullPointer> (kind 6)

A null pointer reached the C library.

=item C<Panic> (kind 7)

The core stopped on an internal fault.

=item C<UnknownError> (kind 8)

The C library returned an unknown error status.

=item C<LibraryNotFound>

The native shared library is missing. The exception text names the search locations or the missing C<RICEMATH_PAULI_LIB> path and the release URL. This exception has no C detail fields.

=item C<Ok> (kind 0)

This class exists for the status table. Successful calls do not throw it.

=back

C<status> returns the C status code. C<kind> and C<kind_name> return its error number and name. C<field> returns the core input name. C<reason> returns the cause in words. C<position> returns the zero-based C argument number, or C<undef> when absent. C<expected>, C<found>, C<index>, C<expected_value> and C<found_value> return optional details. They are C<undef> when C supplies no value. C<index> is distinct from C<position>. String conversion gives the kind name, field and reason for a C failure. The internal C<throw> method throws an object with the supplied fields. The internal C<from_detail> method maps a C detail record to its subclass. When a call fails, output storage may have changed.

Catch an exception with C<eval>. Save C<$@> at once. Check its class before you call an accessor:

    my $ok = eval { apply_h( $t, 1 ); 1 };
    if ( !$ok ) {
        my $error = $@;
        die $error if !ref $error || !$error->isa('Math::RiceMath::Pauli::Error');
        print $error->field, "\n";
    }

If a random callback throws, further user callbacks are skipped. The original exception is rethrown unchanged after C returns.

=head1 NUMBER TYPES AND ACCURACY

Counts and indices are whole numbers. Quantum values have 1 to 16384 qubits. Words are unsigned 64-bit integers. Use a 64-bit Perl build. Phases are integers from 0 through 3, the exponent of C<i>. Predicates return the integers 0 and 1. Text values are strings. No function takes or returns a floating-point number. There is no single-precision form. Results use whole numbers and bits only. They are exact, with no rounding and no tolerance. Tests compare the Perl results with Rust results word by word and check the generated reference fixtures.

=head1 SEE ALSO

L<Math::RiceMath::Pauli::Error>, L<Math::RiceMath::Pauli::FFI>,
L<Math::RiceMath>, L<FFI::Platypus>,
L<https://github.com/ricemath/ricemath-pauli/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>.

=head1 SUPPORT

Report faults or ask questions at
L<https://github.com/ricemath/ricemath-pauli/issues>.
The CPAN documentation is at L<https://metacpan.org/pod/Math::RiceMath::Pauli>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice.
Licensed under MIT OR Apache-2.0, at your option.
L<https://justanyone.com> is the author's home page.

=cut
