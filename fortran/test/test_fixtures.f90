! Replays tests/fixtures/ops.tsv (conjugate rows) and tests/data/conjugate_inverse.tsv
! through the C library. RICEMATH_FIXTURES names the fixture folder; the data folder is ../data.
program test_fixtures
  use, intrinsic :: iso_c_binding
  use ricemath_pauli
  use rm_test_util
  implicit none
  character(len=1024) :: dir
  integer :: stat, passed, failed
  call get_environment_variable('RICEMATH_FIXTURES', dir, status=stat)
  if (stat /= 0) then
    print '(A)', 'RICEMATH_FIXTURES is not set'
    stop 2
  end if
  passed = 0
  failed = 0
  call replay(trim(dir)//'/ops.tsv', 4, passed, failed)
  call replay(trim(dir)//'/../data/conjugate_inverse.tsv', 6, passed, failed)
  print '(A,I0,A,I0)', 'pass ', passed, ' fail ', failed
  if (failed == 0 .and. passed > 0) then
    print '(A)', 'FORTRAN FIXTURES OK'
  else
    print '(A)', 'FORTRAN FIXTURES FAILED'
    stop 1
  end if
contains
  subroutine replay(path, kind, passed, failed)
    character(len=*), intent(in) :: path
    integer, intent(in) :: kind
    integer, intent(inout) :: passed, failed
    character(len=LINE_LEN) :: line
    character(len=LINE_LEN) :: f(6)
    character(len=:), allocatable :: tab, pau, expect, got
    integer :: u, ios, nf, fn, ok
    integer(c_int32_t) :: rc
    type(rm_pauli_tableau) :: t
    type(rm_pauli_string) :: p, o
    integer(c_int64_t), allocatable, target :: bw(:), sw(:), xw(:), zw(:), ox(:), oz(:)
    integer(c_int64_t), target :: work(40)
    logical :: good, isconj
    open(newunit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      print '(A,A)', 'cannot open ', path
      failed = failed + 1
      return
    end if
    do
      read(u, '(A)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#') cycle
      nf = split_tabs(line, f, 6)
      if (kind == 4) then
        if (nf < 4) cycle
        if (trim(f(1)) /= 'conjugate') cycle
        tab = trim(f(2)); pau = trim(f(3)); expect = trim(f(4))
      else
        if (nf < 5) cycle
        if (trim(f(1)) /= 'conjugate_inverse') cycle
        tab = trim(f(3)); pau = trim(f(4)); expect = trim(f(5))
      end if
      isconj = (kind == 4)
      good = parse_t(tab, t, bw, sw)
      if (good) good = parse_p(pau, p, xw, zw)
      if (good) then
        allocate(ox(size(xw)), oz(size(zw)))
        ox = 0; oz = 0
        o%n = p%n; o%x = c_loc(ox); o%z = c_loc(oz); o%phase = 0
        if (isconj) then
          rc = rm_pauli_conjugate(t, p, o)
        else
          work = 0
          rc = rm_pauli_conjugate_inverse(t, p, o, work, 2_c_size_t * size(xw, kind=c_size_t))
        end if
        good = rc == 0
        if (good) got = pauli_text(o)
        deallocate(ox, oz)
      else
        rc = 1
      end if
      if (expect == 'ERROR') then
        ok = merge(1, 0, .not. good)
      else
        ok = merge(1, 0, good)
        if (good) ok = merge(1, 0, got == expect)
      end if
      if (ok == 1) then
        passed = passed + 1
      else
        failed = failed + 1
        if (failed <= 10) print '(A,A,A,A)', 'FAIL ', trim(f(1)), ' ', expect
      end if
    end do
    close(u)
    fn = 0
  end subroutine replay
end program test_fixtures
