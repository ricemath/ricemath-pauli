! Helpers for the Fortran tests: tab split, parse of Pauli strings and tableaux, write to text.
module rm_test_util
  use, intrinsic :: iso_c_binding
  use ricemath_pauli
  implicit none
  integer, parameter :: LINE_LEN = 20000
contains
  ! Split a line at tabs into fields (at most nmax). Returns the field count.
  integer function split_tabs(line, fields, nmax) result(cnt)
    character(len=*), intent(in) :: line
    character(len=*), intent(out) :: fields(:)
    integer, intent(in) :: nmax
    integer :: i, start, ll
    ll = len_trim(line)
    cnt = 0
    start = 1
    fields = ''
    do i = 1, ll + 1
      if (i == ll + 1 .or. line(min(i, ll):min(i, ll)) == achar(9)) then
        if (i == ll + 1 .and. ll == 0) exit
        if (i <= ll .and. line(i:i) /= achar(9)) cycle
        if (cnt < nmax) then
          cnt = cnt + 1
          if (i > start) fields(cnt) = line(start:i - 1)
        end if
        start = i + 1
      end if
    end do
  end function split_tabs

  logical function parse_p(txt, p, xw, zw) result(ok)
    character(len=*), intent(in) :: txt
    type(rm_pauli_string), intent(inout) :: p
    integer(c_int64_t), allocatable, target, intent(inout) :: xw(:), zw(:)
    integer(c_size_t) :: w, cnt
    character(kind=c_char) :: s(len(txt))
    integer :: i
    cnt = 0
    do i = 1, len(txt)
      s(i) = txt(i:i)
      if (index('IXYZ', txt(i:i)) > 0) cnt = cnt + 1
    end do
    ok = .false.
    if (cnt == 0) cnt = 1
    if (rm_pauli_words(cnt, w) /= 0) return
    if (allocated(xw)) deallocate(xw)
    if (allocated(zw)) deallocate(zw)
    allocate(xw(w), zw(w))
    xw = 0
    zw = 0
    p%x = c_loc(xw)
    p%z = c_loc(zw)
    ok = rm_pauli_parse_pauli(s, int(len(txt), c_size_t), p, w) == 0
  end function parse_p

  logical function parse_t(txt, t, bw, sw) result(ok)
    character(len=*), intent(in) :: txt
    type(rm_pauli_tableau), intent(inout) :: t
    integer(c_int64_t), allocatable, target, intent(inout) :: bw(:), sw(:)
    integer(c_size_t) :: bl, sl, nn
    character(kind=c_char) :: s(len(txt))
    integer :: i, commas
    commas = 0
    do i = 1, len(txt)
      s(i) = txt(i:i)
      if (txt(i:i) == ',') commas = commas + 1
    end do
    ok = .false.
    nn = int((commas + 1) / 2, c_size_t)
    if (rm_pauli_tableau_bits_len(nn, bl) /= 0) return
    if (rm_pauli_tableau_signs_len(nn, sl) /= 0) return
    if (allocated(bw)) deallocate(bw)
    if (allocated(sw)) deallocate(sw)
    allocate(bw(bl), sw(sl))
    bw = 0
    sw = 0
    t%bits = c_loc(bw)
    t%signs = c_loc(sw)
    ok = rm_pauli_parse_tableau(s, int(len(txt), c_size_t), t, bl, sl) == 0
  end function parse_t

  function pauli_text(p) result(txt)
    type(rm_pauli_string), intent(in) :: p
    character(len=:), allocatable :: txt
    character(kind=c_char) :: buf(LINE_LEN)
    integer(c_size_t) :: l
    integer :: i
    txt = 'WRITE-ERROR'
    if (rm_pauli_write_pauli(p, buf, int(LINE_LEN, c_size_t), l) /= 0) return
    txt = repeat(' ', int(l))
    do i = 1, int(l)
      txt(i:i) = buf(i)
    end do
  end function pauli_text
end module rm_test_util
