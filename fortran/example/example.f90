! Example: pull the Pauli string +Y back through the tableau of the Hadamard gate with conjugate_inverse.
program example
  use, intrinsic :: iso_c_binding
  use ricemath_pauli
  implicit none
  type(rm_pauli_tableau) :: t
  type(rm_pauli_string) :: p, o
  integer(c_int64_t), target :: bits(4), signs(1), x(1), z(1), ox(1), oz(1), work(2)
  character(kind=c_char) :: src(5), buf(32)
  character(len=5) :: txt = '+Z,+X'
  character(len=1) :: ptxt = 'Y'
  integer(c_size_t) :: bl, sl, w, l
  integer :: i
  character(kind=c_char) :: ps(2)
  bits = 0; signs = 0; x = 0; z = 0; ox = 0; oz = 0; work = 0
  do i = 1, 5
    src(i) = txt(i:i)
  end do
  if (rm_pauli_tableau_bits_len(1_c_size_t, bl) /= 0) stop 1
  if (rm_pauli_tableau_signs_len(1_c_size_t, sl) /= 0) stop 1
  t%bits = c_loc(bits); t%signs = c_loc(signs)
  if (rm_pauli_parse_tableau(src, 5_c_size_t, t, bl, sl) /= 0) stop 1
  if (rm_pauli_words(1_c_size_t, w) /= 0) stop 1
  p%x = c_loc(x); p%z = c_loc(z)
  ps = ['+', ptxt]
  if (rm_pauli_parse_pauli(ps, 2_c_size_t, p, w) /= 0) stop 1
  o%n = p%n; o%x = c_loc(ox); o%z = c_loc(oz)
  if (rm_pauli_conjugate_inverse(t, p, o, work, 2_c_size_t) /= 0) stop 1
  if (rm_pauli_write_pauli(o, buf, 32_c_size_t, l) /= 0) stop 1
  print '(A,32A)', 'conjugate_inverse(H, +Y) = ', (buf(i), i = 1, int(l))
end program example
