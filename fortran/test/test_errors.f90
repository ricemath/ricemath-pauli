! Invalid input: a tableau of 2 qubits with a Pauli string of 1 qubit is rejected, the output stays unchanged,
! and a work buffer that is too short is rejected by conjugate_inverse.
program test_errors
  use, intrinsic :: iso_c_binding
  use ricemath_pauli
  use rm_test_util
  implicit none
  type(rm_pauli_tableau) :: t
  type(rm_pauli_string) :: p, o
  type(rm_pauli_error_detail) :: det
  integer(c_int64_t), allocatable, target :: bw(:), sw(:), xw(:), zw(:)
  integer(c_int64_t), target :: ox(1), oz(1), work(4)
  integer(c_int32_t) :: rc
  integer :: bad
  bad = 0
  if (.not. parse_t('+XI,+IX,+ZI,+IZ', t, bw, sw)) bad = bad + 1
  if (.not. parse_p('+X', p, xw, zw)) bad = bad + 1
  ox = 0; oz = 0; work = 0
  o%n = 1; o%x = c_loc(ox); o%z = c_loc(oz); o%phase = 0
  rc = rm_pauli_conjugate_inverse(t, p, o, work, 4_c_size_t, det)
  if (rc == 0) then
    print '(A)', 'size mismatch was accepted'
    bad = bad + 1
  end if
  if (ox(1) /= 0 .or. oz(1) /= 0 .or. o%phase /= 0) then
    print '(A)', 'output changed after an error'
    bad = bad + 1
  end if
  if (rm_pauli_error_kind(rc) == 0) bad = bad + 1
  ! a string that is not a Pauli string
  if (parse_p('+Q', p, xw, zw)) then
    print '(A)', 'bad text was accepted'
    bad = bad + 1
  end if
  if (bad == 0) then
    print '(A)', 'FORTRAN ERRORS OK'
  else
    print '(A)', 'FORTRAN ERRORS FAILED'
    stop 1
  end if
end program test_errors
