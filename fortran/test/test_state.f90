! Replays tests/data/state_measure.tsv (exact, no tolerance) through the C library: outcome, random flag,
! the stabilizer rows after the measurement, the canonical form and equality. Then one invalid input.
program test_state
  use, intrinsic :: iso_c_binding
  use ricemath_pauli
  use rm_test_util
  implicit none
  character(len=1024) :: dir
  character(len=LINE_LEN) :: line
  character(len=LINE_LEN) :: f(10)
  integer :: stat, u, ios, nf, n, passed, failed
  call get_environment_variable('RICEMATH_FIXTURES', dir, status=stat)
  if (stat /= 0) then
    print '(A)', 'RICEMATH_FIXTURES is not set'
    stop 2
  end if
  passed = 0
  failed = 0
  open(newunit=u, file=trim(dir)//'/../data/state_measure.tsv', status='old', action='read', iostat=ios)
  if (ios /= 0) then
    print '(A)', 'cannot open state_measure.tsv'
    stop 2
  end if
  do
    read(u, '(A)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == '#') cycle
    nf = split_tabs(line, f, 10)
    if (nf < 9) cycle
    if (trim(f(1)) == 'group') cycle
    read(f(2), *) n
    if (run_row(n)) then
      passed = passed + 1
    else
      failed = failed + 1
    end if
  end do
  close(u)
  if (.not. invalid_input()) failed = failed + 1
  print '(A,I0,A,I0)', 'state rows passed ', passed, ' failed ', failed
  if (failed == 0 .and. passed == 1281) then
    print '(A)', 'FORTRAN STATE OK'
  else
    print '(A)', 'FORTRAN STATE FAILED'
    stop 1
  end if
contains
  logical function make_state(n, circuit, t, bw, sw, gates, ng) result(ok)
    integer, intent(in) :: n
    character(len=*), intent(in) :: circuit
    type(rm_pauli_tableau), intent(inout) :: t
    integer(c_int64_t), allocatable, target, intent(inout) :: bw(:), sw(:)
    type(rm_pauli_gate), intent(inout) :: gates(:)
    integer, intent(out) :: ng
    integer(c_size_t) :: bl, sl
    integer :: i, j, k, e
    character(len=LINE_LEN) :: g
    ok = .false.
    ng = 0
    t%n = int(n, c_size_t)
    if (rm_pauli_tableau_bits_len(t%n, bl) /= 0) return
    if (rm_pauli_tableau_signs_len(t%n, sl) /= 0) return
    allocate(bw(bl), sw(sl))
    bw = 0
    sw = 0
    t%bits = c_loc(bw)
    t%signs = c_loc(sw)
    if (rm_pauli_zero_state(t) /= 0) return
    i = 1
    do while (i <= len_trim(circuit) .and. circuit(1:1) /= '-')
      j = index(circuit(i:), ';')
      if (j == 0) then
        j = len_trim(circuit) + 1
      else
        j = i + j - 1
      end if
      g = circuit(i:j - 1)
      ng = ng + 1
      gates(ng)%kind = gate_kind(trim(g))
      gates(ng)%a = 0
      gates(ng)%b = 0
      k = index(trim(g), ' ')
      read(g(k + 1:), *, iostat=e) gates(ng)%a, gates(ng)%b
      if (e /= 0) read(g(k + 1:), *) gates(ng)%a
      i = j + 1
    end do
    ok = rm_pauli_state_apply_circuit(t, gates, int(ng, c_size_t)) == 0
  end function make_state

  integer(c_int32_t) function gate_kind(g) result(k)
    character(len=*), intent(in) :: g
    character(len=8) :: names(9)
    integer :: i, sp
    names = [character(len=8) :: 'H', 'S', 'SDG', 'X', 'Y', 'Z', 'CX', 'CZ', 'SWAP']
    sp = index(g, ' ')
    k = -1
    do i = 1, 9
      if (g(1:sp - 1) == trim(names(i))) k = int(i - 1, c_int32_t)
    end do
  end function gate_kind

  logical function make_pauli(txt, p, xw, zw) result(ok)
    character(len=*), intent(in) :: txt
    type(rm_pauli_string), intent(inout) :: p
    integer(c_int64_t), allocatable, target, intent(inout) :: xw(:), zw(:)
    integer :: q
    allocate(xw(1), zw(1))
    xw = 0
    zw = 0
    p%n = int(len(txt) - 1, c_size_t)
    do q = 1, len(txt) - 1
      if (txt(q + 1:q + 1) == 'X' .or. txt(q + 1:q + 1) == 'Y') xw(1) = ibset(xw(1), q - 1)
      if (txt(q + 1:q + 1) == 'Z' .or. txt(q + 1:q + 1) == 'Y') zw(1) = ibset(zw(1), q - 1)
    end do
    p%x = c_loc(xw)
    p%z = c_loc(zw)
    p%phase = 0
    if (txt(1:1) == '-') p%phase = 2
    ok = .true.
  end function make_pauli

  logical function run_row(n) result(ok)
    integer, intent(in) :: n
    type(rm_pauli_tableau) :: t
    type(rm_pauli_string) :: p, row
    type(rm_pauli_gate) :: gates(64)
    integer(c_int64_t), allocatable, target :: bw(:), sw(:), xw(:), zw(:), work(:), rw(:), gs(:)
    integer(c_int64_t), target :: ox(1), oz(1)
    integer(c_size_t) :: wl, cl
    integer(c_int32_t) :: outcome, random, ex, bit
    integer :: ng, i, q
    character(len=:), allocatable :: txt
    character(len=LINE_LEN) :: group
    ok = .false.
    if (.not. make_state(n, trim(f(3)), t, bw, sw, gates, ng)) return
    if (rm_pauli_state_work_len(t%n, wl) /= 0) return
    allocate(work(wl))
    work = 0
    read(f(5), *) bit
    outcome = 0
    random = 0
    select case (trim(f(1)))
    case ('expect')
      if (.not. make_pauli(trim(f(4)), p, xw, zw)) return
      if (rm_pauli_expectation(t, p, work, wl, ex) /= 0) return
      read(f(6), *) outcome
      ok = ex == outcome
      return
    case ('z')
      q = index(f(4)(2:), 'Z') - 1
      if (rm_pauli_measure_z(t, int(q, c_size_t), bit, work, wl, outcome, random) /= 0) return
    case ('reset')
      read(f(4), *) q
      if (rm_pauli_reset_z(t, int(q, c_size_t), bit, work, wl, outcome, random) /= 0) return
    case default
      if (.not. make_pauli(trim(f(4)), p, xw, zw)) return
      if (rm_pauli_measure_pauli(t, p, bit, work, wl, outcome, random) /= 0) return
    end select
    read(f(6), *) bit
    if (outcome /= bit) return
    read(f(7), *) bit
    if (random /= bit) return
    group = ',' // trim(f(9)) // ','
    ox = 0
    oz = 0
    row%n = t%n
    row%x = c_loc(ox)
    row%z = c_loc(oz)
    do i = 0, n - 1
      if (rm_pauli_tableau_row(t, t%n + int(i, c_size_t), row) /= 0) return
      txt = pauli_text(row)
      if (index(trim(group), ',' // txt // ',') == 0) return
    end do
    if (rm_pauli_canonical_rows_len(t%n, cl) /= 0) return
    allocate(rw(cl), gs(1))
    rw = 0
    gs = 0
    if (rm_pauli_stabilizer_canonical_form(t, rw, cl, gs, 1_c_size_t) /= 0) return
    if (rm_pauli_states_equal(t, t, work, wl, ex) /= 0) return
    ok = ex /= 0
  end function run_row

  ! Given a state of 2 qubits, when qubit 2 is measured, then the call returns invalid_input and leaves the state.
  logical function invalid_input() result(ok)
    type(rm_pauli_tableau) :: t
    type(rm_pauli_gate) :: gates(1)
    integer(c_int64_t), allocatable, target :: bw(:), sw(:), work(:)
    integer(c_int64_t) :: before(8)
    integer(c_size_t) :: wl
    integer(c_int32_t) :: outcome, random, rc
    integer :: ng
    ok = .false.
    if (.not. make_state(2, '-', t, bw, sw, gates, ng)) return
    if (rm_pauli_state_work_len(t%n, wl) /= 0) return
    allocate(work(wl))
    work = 0
    before = bw(1:8)
    rc = rm_pauli_measure_z(t, 2_c_size_t, 0_c_int32_t, work, wl, outcome, random)
    ok = rc /= 0 .and. rm_pauli_error_kind(rc) == 1 .and. all(before == bw(1:8))
  end function invalid_input
end program test_state
