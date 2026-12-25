! Fortran interface to the ricemath-pauli C library (capi/include/ricemath_pauli.h).
! Each function has the name and the arguments of the C function. Unsigned 64-bit
! words are integer(c_int64_t): the bit pattern is the same. Pass no detail
! argument to get a null detail pointer.
module ricemath_pauli
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer(c_int32_t), parameter, public :: RM_PAULI_OK = 0
  integer(c_int32_t), parameter, public :: RM_PAULI_INVALID_INPUT = 1
  integer(c_int32_t), parameter, public :: RM_PAULI_SIZE_MISMATCH = 2
  integer(c_int32_t), parameter, public :: RM_PAULI_NOT_SYMPLECTIC = 3
  integer(c_int32_t), parameter, public :: RM_PAULI_PARSE = 4
  integer(c_int32_t), parameter, public :: RM_PAULI_BUFFER_TOO_SMALL = 5
  integer(c_int32_t), parameter, public :: RM_PAULI_NULL_POINTER = 6
  integer(c_int32_t), parameter, public :: RM_PAULI_PANIC = 7
  integer(c_int32_t), parameter, public :: RM_PAULI_UNKNOWN_ERROR = 8
  integer(c_int32_t), parameter, public :: RM_PAULI_LETTER_I = 0
  integer(c_int32_t), parameter, public :: RM_PAULI_LETTER_X = 1
  integer(c_int32_t), parameter, public :: RM_PAULI_LETTER_Y = 2
  integer(c_int32_t), parameter, public :: RM_PAULI_LETTER_Z = 3
  integer(c_int32_t), parameter, public :: RM_PAULI_GATE_H = 0
  integer(c_int32_t), parameter, public :: RM_PAULI_GATE_S = 1
  integer(c_int32_t), parameter, public :: RM_PAULI_GATE_S_DAG = 2
  integer(c_int32_t), parameter, public :: RM_PAULI_GATE_X = 3
  integer(c_int32_t), parameter, public :: RM_PAULI_GATE_Y = 4
  integer(c_int32_t), parameter, public :: RM_PAULI_GATE_Z = 5
  integer(c_int32_t), parameter, public :: RM_PAULI_GATE_CX = 6
  integer(c_int32_t), parameter, public :: RM_PAULI_GATE_CZ = 7
  integer(c_int32_t), parameter, public :: RM_PAULI_GATE_SWAP = 8
  integer(c_size_t), parameter, public :: RM_PAULI_MAX_QUBITS = 16384_c_size_t

  type, bind(C), public :: rm_pauli_string
    integer(c_size_t) :: n = 0
    type(c_ptr) :: x = c_null_ptr
    type(c_ptr) :: z = c_null_ptr
    integer(c_int32_t) :: phase = 0
  end type rm_pauli_string

  type, bind(C), public :: rm_pauli_tableau
    integer(c_size_t) :: n = 0
    type(c_ptr) :: bits = c_null_ptr
    type(c_ptr) :: signs = c_null_ptr
  end type rm_pauli_tableau

  type, bind(C), public :: rm_pauli_gate
    integer(c_int32_t) :: kind = 0
    integer(c_size_t) :: a = 0
    integer(c_size_t) :: b = 0
  end type rm_pauli_gate

  type, bind(C), public :: rm_pauli_error_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0
    real(c_double) :: found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type rm_pauli_error_detail

  public :: rm_pauli_c_to_string, rm_pauli_kind_name, rm_pauli_detail_field

  interface
      function rm_pauli_words(n, out, detail) bind(C, name="rm_pauli_words") result(code)
        import
        implicit none
        integer(c_size_t), value :: n
        integer(c_size_t), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_words
      function rm_pauli_tableau_bits_len(n, out, detail) bind(C, name="rm_pauli_tableau_bits_len") result(code)
        import
        implicit none
        integer(c_size_t), value :: n
        integer(c_size_t), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_tableau_bits_len
      function rm_pauli_tableau_signs_len(n, out, detail) bind(C, name="rm_pauli_tableau_signs_len") result(code)
        import
        implicit none
        integer(c_size_t), value :: n
        integer(c_size_t), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_tableau_signs_len
      function rm_pauli_synthesis_bound(n, out, detail) bind(C, name="rm_pauli_synthesis_bound") result(code)
        import
        implicit none
        integer(c_size_t), value :: n
        integer(c_size_t), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_synthesis_bound
      function rm_pauli_identity(out, detail) bind(C, name="rm_pauli_identity") result(code)
        import
        implicit none
        type(rm_pauli_string), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_identity
      function rm_pauli_letter(p, q, out, detail) bind(C, name="rm_pauli_letter") result(code)
        import
        implicit none
        type(rm_pauli_string), intent(in) :: p
        integer(c_size_t), value :: q
        integer(c_int32_t), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_letter
      function rm_pauli_set_letter(p, q, letter, detail) bind(C, name="rm_pauli_set_letter") result(code)
        import
        implicit none
        type(rm_pauli_string), intent(inout) :: p
        integer(c_size_t), value :: q
        integer(c_int32_t), value :: letter
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_set_letter
      function rm_pauli_weight(p, out, detail) bind(C, name="rm_pauli_weight") result(code)
        import
        implicit none
        type(rm_pauli_string), intent(in) :: p
        integer(c_size_t), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_weight
      function rm_pauli_support(p, out, out_len, count, detail) bind(C, name="rm_pauli_support") result(code)
        import
        implicit none
        type(rm_pauli_string), intent(in) :: p
        integer(c_size_t), intent(inout) :: out
        integer(c_size_t), value :: out_len
        integer(c_size_t), intent(inout) :: count
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_support
      function rm_pauli_product(a, b, out, detail) bind(C, name="rm_pauli_product") result(code)
        import
        implicit none
        type(rm_pauli_string), intent(in) :: a
        type(rm_pauli_string), intent(in) :: b
        type(rm_pauli_string), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_product
      function rm_pauli_symplectic_inner_product(a, b, out, detail) bind(C, name="rm_pauli_symplectic_inner_product") result(code)
        import
        implicit none
        type(rm_pauli_string), intent(in) :: a
        type(rm_pauli_string), intent(in) :: b
        integer(c_int8_t), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_symplectic_inner_product
      function rm_pauli_commutes(a, b, out, detail) bind(C, name="rm_pauli_commutes") result(code)
        import
        implicit none
        type(rm_pauli_string), intent(in) :: a
        type(rm_pauli_string), intent(in) :: b
        integer(c_int32_t), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_commutes
      function rm_pauli_apply_h(t, q, detail) bind(C, name="rm_pauli_apply_h") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: q
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_h
      function rm_pauli_apply_s(t, q, detail) bind(C, name="rm_pauli_apply_s") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: q
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_s
      function rm_pauli_apply_s_dag(t, q, detail) bind(C, name="rm_pauli_apply_s_dag") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: q
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_s_dag
      function rm_pauli_apply_x(t, q, detail) bind(C, name="rm_pauli_apply_x") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: q
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_x
      function rm_pauli_apply_y(t, q, detail) bind(C, name="rm_pauli_apply_y") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: q
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_y
      function rm_pauli_apply_z(t, q, detail) bind(C, name="rm_pauli_apply_z") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: q
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_z
      function rm_pauli_apply_cx(t, control, target, detail) bind(C, name="rm_pauli_apply_cx") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: control
        integer(c_size_t), value :: target
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_cx
      function rm_pauli_apply_cz(t, a, b, detail) bind(C, name="rm_pauli_apply_cz") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: a
        integer(c_size_t), value :: b
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_cz
      function rm_pauli_apply_swap(t, a, b, detail) bind(C, name="rm_pauli_apply_swap") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: a
        integer(c_size_t), value :: b
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_swap
      function rm_pauli_tableau_identity(out, detail) bind(C, name="rm_pauli_tableau_identity") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_tableau_identity
      function rm_pauli_is_symplectic(n, bits, bits_len, out, detail) bind(C, name="rm_pauli_is_symplectic") result(code)
        import
        implicit none
        integer(c_size_t), value :: n
        integer(c_int64_t), intent(in) :: bits(*)
        integer(c_size_t), value :: bits_len
        integer(c_int32_t), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_is_symplectic
      function rm_pauli_tableau_row(t, r, out, detail) bind(C, name="rm_pauli_tableau_row") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(in) :: t
        integer(c_size_t), value :: r
        type(rm_pauli_string), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_tableau_row
      function rm_pauli_apply_gate(t, gate, detail) bind(C, name="rm_pauli_apply_gate") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        type(rm_pauli_gate), intent(in) :: gate
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_gate
      function rm_pauli_apply_circuit(t, gates, gates_len, detail) bind(C, name="rm_pauli_apply_circuit") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        type(rm_pauli_gate), intent(in) :: gates(*)
        integer(c_size_t), value :: gates_len
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_circuit
      function rm_pauli_conjugate(t, p, out, detail) bind(C, name="rm_pauli_conjugate") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(in) :: t
        type(rm_pauli_string), intent(in) :: p
        type(rm_pauli_string), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_conjugate
      function rm_pauli_compose(first, second, out, detail) bind(C, name="rm_pauli_compose") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(in) :: first
        type(rm_pauli_tableau), intent(in) :: second
        type(rm_pauli_tableau), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_compose
      function rm_pauli_inverse(t, out, detail) bind(C, name="rm_pauli_inverse") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(in) :: t
        type(rm_pauli_tableau), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_inverse
      function rm_pauli_random_clifford(out, rng, ctx, detail) bind(C, name="rm_pauli_random_clifford") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: out
        type(c_funptr), value :: rng
        type(c_ptr), value :: ctx
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_random_clifford
      function rm_pauli_synthesize(t, work, gates, gates_len, count, detail) bind(C, name="rm_pauli_synthesize") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(in) :: t
        type(rm_pauli_tableau), intent(inout) :: work
        type(rm_pauli_gate), intent(inout) :: gates(*)
        integer(c_size_t), value :: gates_len
        integer(c_size_t), intent(inout) :: count
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_synthesize
      function rm_pauli_parse_pauli(s, s_len, out, words_len, detail) bind(C, name="rm_pauli_parse_pauli") result(code)
        import
        implicit none
        character(kind=c_char), intent(in) :: s(*)
        integer(c_size_t), value :: s_len
        type(rm_pauli_string), intent(inout) :: out
        integer(c_size_t), value :: words_len
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_parse_pauli
      function rm_pauli_write_pauli(p, buf, buf_len, len, detail) bind(C, name="rm_pauli_write_pauli") result(code)
        import
        implicit none
        type(rm_pauli_string), intent(in) :: p
        character(kind=c_char), intent(inout) :: buf(*)
        integer(c_size_t), value :: buf_len
        integer(c_size_t), intent(inout) :: len
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_write_pauli
      function rm_pauli_parse_tableau(s, s_len, out, bits_len, signs_len, detail) bind(C, name="rm_pauli_parse_tableau") result(code)
        import
        implicit none
        character(kind=c_char), intent(in) :: s(*)
        integer(c_size_t), value :: s_len
        type(rm_pauli_tableau), intent(inout) :: out
        integer(c_size_t), value :: bits_len
        integer(c_size_t), value :: signs_len
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_parse_tableau
      function rm_pauli_write_tableau(t, buf, buf_len, len, detail) bind(C, name="rm_pauli_write_tableau") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(in) :: t
        character(kind=c_char), intent(inout) :: buf(*)
        integer(c_size_t), value :: buf_len
        integer(c_size_t), intent(inout) :: len
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_write_tableau
      function rm_pauli_error_kind(c) bind(C, name="rm_pauli_error_kind") result(code)
        import
        implicit none
        integer(c_int32_t), value :: c
        integer(c_int32_t) :: code
      end function rm_pauli_error_kind
      function rm_pauli_error_kind_name(c) bind(C, name="rm_pauli_error_kind_name") result(code)
        import
        implicit none
        integer(c_int32_t), value :: c
        type(c_ptr) :: code
      end function rm_pauli_error_kind_name
      function rm_pauli_version() bind(C, name="rm_pauli_version") result(code)
        import
        implicit none
        type(c_ptr) :: code
      end function rm_pauli_version
      function rm_pauli_apply_sqrt_x(t, q, detail) bind(C, name="rm_pauli_apply_sqrt_x") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: q
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_sqrt_x
      function rm_pauli_apply_sqrt_x_dag(t, q, detail) bind(C, name="rm_pauli_apply_sqrt_x_dag") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: q
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_sqrt_x_dag
      function rm_pauli_apply_sqrt_y(t, q, detail) bind(C, name="rm_pauli_apply_sqrt_y") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: q
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_sqrt_y
      function rm_pauli_apply_sqrt_y_dag(t, q, detail) bind(C, name="rm_pauli_apply_sqrt_y_dag") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: q
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_sqrt_y_dag
      function rm_pauli_conjugate_inverse(t, p, out, work, work_len, detail) bind(C, name="rm_pauli_conjugate_inverse") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(in) :: t
        type(rm_pauli_string), intent(in) :: p
        type(rm_pauli_string), intent(inout) :: out
        integer(c_int64_t), intent(inout) :: work(*)
        integer(c_size_t), value :: work_len
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_conjugate_inverse
      function rm_pauli_random_pauli(out, rng, ctx, detail) bind(C, name="rm_pauli_random_pauli") result(code)
        import
        implicit none
        type(rm_pauli_string), intent(inout) :: out
        type(c_funptr), value :: rng
        type(c_ptr), value :: ctx
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_random_pauli
      function rm_pauli_random_pauli_nonidentity(out, rng, ctx, detail) bind(C, name="rm_pauli_random_pauli_nonidentity") result(code)
        import
        implicit none
        type(rm_pauli_string), intent(inout) :: out
        type(c_funptr), value :: rng
        type(c_ptr), value :: ctx
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_random_pauli_nonidentity
      function rm_pauli_apply_cy(t, control, target, detail) bind(C, name="rm_pauli_apply_cy") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: control
        integer(c_size_t), value :: target
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_cy
      function rm_pauli_apply_iswap(t, a, b, detail) bind(C, name="rm_pauli_apply_iswap") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: a
        integer(c_size_t), value :: b
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_iswap
      function rm_pauli_apply_iswap_dag(t, a, b, detail) bind(C, name="rm_pauli_apply_iswap_dag") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: a
        integer(c_size_t), value :: b
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_iswap_dag
      function rm_pauli_apply_sqrt_xx(t, a, b, detail) bind(C, name="rm_pauli_apply_sqrt_xx") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: a
        integer(c_size_t), value :: b
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_sqrt_xx
      function rm_pauli_apply_sqrt_xx_dag(t, a, b, detail) bind(C, name="rm_pauli_apply_sqrt_xx_dag") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: a
        integer(c_size_t), value :: b
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_sqrt_xx_dag
      function rm_pauli_apply_sqrt_yy(t, a, b, detail) bind(C, name="rm_pauli_apply_sqrt_yy") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: a
        integer(c_size_t), value :: b
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_sqrt_yy
      function rm_pauli_apply_sqrt_yy_dag(t, a, b, detail) bind(C, name="rm_pauli_apply_sqrt_yy_dag") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: a
        integer(c_size_t), value :: b
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_sqrt_yy_dag
      function rm_pauli_apply_sqrt_zz(t, a, b, detail) bind(C, name="rm_pauli_apply_sqrt_zz") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: a
        integer(c_size_t), value :: b
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_sqrt_zz
      function rm_pauli_apply_sqrt_zz_dag(t, a, b, detail) bind(C, name="rm_pauli_apply_sqrt_zz_dag") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: a
        integer(c_size_t), value :: b
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_apply_sqrt_zz_dag
      function rm_pauli_pauli_to_z_bound(n, out, detail) bind(C, name="rm_pauli_pauli_to_z_bound") result(code)
        import
        implicit none
        integer(c_size_t), value :: n
        integer(c_size_t), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_pauli_to_z_bound
      function rm_pauli_parse_pauli_sparse(s, s_len, n, out, words_len, detail) bind(C, name="rm_pauli_parse_pauli_sparse") result(code)
        import
        implicit none
        character(kind=c_char), intent(in) :: s(*)
        integer(c_size_t), value :: s_len
        integer(c_size_t), value :: n
        type(rm_pauli_string), intent(inout) :: out
        integer(c_size_t), value :: words_len
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_parse_pauli_sparse
      function rm_pauli_parse_pauli_reversed(s, s_len, out, words_len, detail) bind(C, name="rm_pauli_parse_pauli_reversed") result(code)
        import
        implicit none
        character(kind=c_char), intent(in) :: s(*)
        integer(c_size_t), value :: s_len
        type(rm_pauli_string), intent(inout) :: out
        integer(c_size_t), value :: words_len
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_parse_pauli_reversed
      function rm_pauli_write_pauli_sparse(p, buf, buf_len, len, detail) bind(C, name="rm_pauli_write_pauli_sparse") result(code)
        import
        implicit none
        type(rm_pauli_string), intent(in) :: p
        character(kind=c_char), intent(inout) :: buf(*)
        integer(c_size_t), value :: buf_len
        integer(c_size_t), intent(inout) :: len
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_write_pauli_sparse
      function rm_pauli_write_pauli_reversed(p, buf, buf_len, len, detail) bind(C, name="rm_pauli_write_pauli_reversed") result(code)
        import
        implicit none
        type(rm_pauli_string), intent(in) :: p
        character(kind=c_char), intent(inout) :: buf(*)
        integer(c_size_t), value :: buf_len
        integer(c_size_t), intent(inout) :: len
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_write_pauli_reversed
      function rm_pauli_invert_circuit(n, gates, gates_len, out, out_len, detail) bind(C, name="rm_pauli_invert_circuit") result(code)
        import
        implicit none
        integer(c_size_t), value :: n
        type(rm_pauli_gate), intent(in) :: gates(*)
        integer(c_size_t), value :: gates_len
        type(rm_pauli_gate), intent(inout) :: out(*)
        integer(c_size_t), value :: out_len
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_invert_circuit
      function rm_pauli_cancel_inverse_pairs(n, gates, gates_len, count, detail) bind(C, name="rm_pauli_cancel_inverse_pairs") result(code)
        import
        implicit none
        integer(c_size_t), value :: n
        type(rm_pauli_gate), intent(inout) :: gates(*)
        integer(c_size_t), value :: gates_len
        integer(c_size_t), intent(inout) :: count
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_cancel_inverse_pairs
      function rm_pauli_propagate_pauli(gates, gates_len, p, detail) bind(C, name="rm_pauli_propagate_pauli") result(code)
        import
        implicit none
        type(rm_pauli_gate), intent(in) :: gates(*)
        integer(c_size_t), value :: gates_len
        type(rm_pauli_string), intent(inout) :: p
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_propagate_pauli
      function rm_pauli_propagate_pauli_back(gates, gates_len, p, detail) bind(C, name="rm_pauli_propagate_pauli_back") result(code)
        import
        implicit none
        type(rm_pauli_gate), intent(in) :: gates(*)
        integer(c_size_t), value :: gates_len
        type(rm_pauli_string), intent(inout) :: p
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_propagate_pauli_back
      function rm_pauli_pauli_to_z_circuit(p, gates, gates_len, count, target, detail) bind(C, name="rm_pauli_pauli_to_z_circuit") result(code)
        import
        implicit none
        type(rm_pauli_string), intent(in) :: p
        type(rm_pauli_gate), intent(inout) :: gates(*)
        integer(c_size_t), value :: gates_len
        integer(c_size_t), intent(inout) :: count
        integer(c_size_t), intent(inout) :: target
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_pauli_to_z_circuit
      function rm_pauli_state_work_len(n, out, detail) bind(C, name="rm_pauli_state_work_len") result(code)
        import
        implicit none
        integer(c_size_t), value :: n
        integer(c_size_t), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_state_work_len
      function rm_pauli_canonical_rows_len(n, out, detail) bind(C, name="rm_pauli_canonical_rows_len") result(code)
        import
        implicit none
        integer(c_size_t), value :: n
        integer(c_size_t), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_canonical_rows_len
      function rm_pauli_zero_state(out, detail) bind(C, name="rm_pauli_zero_state") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_zero_state
      function rm_pauli_state_apply_gate(t, gate, detail) bind(C, name="rm_pauli_state_apply_gate") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        type(rm_pauli_gate), intent(in) :: gate
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_state_apply_gate
      function rm_pauli_state_apply_circuit(t, gates, gates_len, detail) bind(C, name="rm_pauli_state_apply_circuit") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        type(rm_pauli_gate), intent(in) :: gates(*)
        integer(c_size_t), value :: gates_len
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_state_apply_circuit
      function rm_pauli_measure_z(t, qubit, random_bit, work, work_len, outcome, random, detail) bind(C, name="rm_pauli_measure_z") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: qubit
        integer(c_int32_t), value :: random_bit
        integer(c_int64_t), intent(inout) :: work(*)
        integer(c_size_t), value :: work_len
        integer(c_int32_t), intent(inout) :: outcome
        integer(c_int32_t), intent(inout) :: random
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_measure_z
      function rm_pauli_measure_pauli(t, p, random_bit, work, work_len, outcome, random, detail) bind(C, name="rm_pauli_measure_pauli") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        type(rm_pauli_string), intent(in) :: p
        integer(c_int32_t), value :: random_bit
        integer(c_int64_t), intent(inout) :: work(*)
        integer(c_size_t), value :: work_len
        integer(c_int32_t), intent(inout) :: outcome
        integer(c_int32_t), intent(inout) :: random
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_measure_pauli
      function rm_pauli_expectation(t, p, work, work_len, out, detail) bind(C, name="rm_pauli_expectation") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(in) :: t
        type(rm_pauli_string), intent(in) :: p
        integer(c_int64_t), intent(inout) :: work(*)
        integer(c_size_t), value :: work_len
        integer(c_int32_t), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_expectation
      function rm_pauli_reset_z(t, qubit, random_bit, work, work_len, outcome, random, detail) bind(C, name="rm_pauli_reset_z") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(inout) :: t
        integer(c_size_t), value :: qubit
        integer(c_int32_t), value :: random_bit
        integer(c_int64_t), intent(inout) :: work(*)
        integer(c_size_t), value :: work_len
        integer(c_int32_t), intent(inout) :: outcome
        integer(c_int32_t), intent(inout) :: random
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_reset_z
      function rm_pauli_stabilizer_canonical_form(t, rows, rows_len, signs, signs_len, detail) bind(C, name="rm_pauli_stabilizer_canonical_form") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(in) :: t
        integer(c_int64_t), intent(inout) :: rows(*)
        integer(c_size_t), value :: rows_len
        integer(c_int64_t), intent(inout) :: signs(*)
        integer(c_size_t), value :: signs_len
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_stabilizer_canonical_form
      function rm_pauli_states_equal(a, b, work, work_len, out, detail) bind(C, name="rm_pauli_states_equal") result(code)
        import
        implicit none
        type(rm_pauli_tableau), intent(in) :: a
        type(rm_pauli_tableau), intent(in) :: b
        integer(c_int64_t), intent(inout) :: work(*)
        integer(c_size_t), value :: work_len
        integer(c_int32_t), intent(inout) :: out
        type(rm_pauli_error_detail), optional, intent(inout) :: detail
        integer(c_int32_t) :: code
      end function rm_pauli_states_equal
  end interface

  public :: rm_pauli_words
  public :: rm_pauli_tableau_bits_len
  public :: rm_pauli_tableau_signs_len
  public :: rm_pauli_synthesis_bound
  public :: rm_pauli_identity
  public :: rm_pauli_letter
  public :: rm_pauli_set_letter
  public :: rm_pauli_weight
  public :: rm_pauli_support
  public :: rm_pauli_product
  public :: rm_pauli_symplectic_inner_product
  public :: rm_pauli_commutes
  public :: rm_pauli_apply_h
  public :: rm_pauli_apply_s
  public :: rm_pauli_apply_s_dag
  public :: rm_pauli_apply_x
  public :: rm_pauli_apply_y
  public :: rm_pauli_apply_z
  public :: rm_pauli_apply_cx
  public :: rm_pauli_apply_cz
  public :: rm_pauli_apply_swap
  public :: rm_pauli_tableau_identity
  public :: rm_pauli_is_symplectic
  public :: rm_pauli_tableau_row
  public :: rm_pauli_apply_gate
  public :: rm_pauli_apply_circuit
  public :: rm_pauli_state_work_len
  public :: rm_pauli_canonical_rows_len
  public :: rm_pauli_zero_state
  public :: rm_pauli_state_apply_gate
  public :: rm_pauli_state_apply_circuit
  public :: rm_pauli_measure_z
  public :: rm_pauli_measure_pauli
  public :: rm_pauli_expectation
  public :: rm_pauli_reset_z
  public :: rm_pauli_stabilizer_canonical_form
  public :: rm_pauli_states_equal
  public :: rm_pauli_conjugate
  public :: rm_pauli_compose
  public :: rm_pauli_inverse
  public :: rm_pauli_random_clifford
  public :: rm_pauli_synthesize
  public :: rm_pauli_parse_pauli
  public :: rm_pauli_write_pauli
  public :: rm_pauli_parse_tableau
  public :: rm_pauli_write_tableau
  public :: rm_pauli_error_kind
  public :: rm_pauli_error_kind_name
  public :: rm_pauli_version
  public :: rm_pauli_apply_sqrt_x
  public :: rm_pauli_apply_sqrt_x_dag
  public :: rm_pauli_apply_sqrt_y
  public :: rm_pauli_apply_sqrt_y_dag
  public :: rm_pauli_conjugate_inverse
  public :: rm_pauli_random_pauli
  public :: rm_pauli_random_pauli_nonidentity
  public :: rm_pauli_apply_cy
  public :: rm_pauli_apply_iswap
  public :: rm_pauli_apply_iswap_dag
  public :: rm_pauli_apply_sqrt_xx
  public :: rm_pauli_apply_sqrt_xx_dag
  public :: rm_pauli_apply_sqrt_yy
  public :: rm_pauli_apply_sqrt_yy_dag
  public :: rm_pauli_apply_sqrt_zz
  public :: rm_pauli_apply_sqrt_zz_dag
  public :: rm_pauli_pauli_to_z_bound
  public :: rm_pauli_parse_pauli_sparse
  public :: rm_pauli_parse_pauli_reversed
  public :: rm_pauli_write_pauli_sparse
  public :: rm_pauli_write_pauli_reversed
  public :: rm_pauli_invert_circuit
  public :: rm_pauli_cancel_inverse_pairs
  public :: rm_pauli_propagate_pauli
  public :: rm_pauli_propagate_pauli_back
  public :: rm_pauli_pauli_to_z_circuit

contains

  ! Copy a C string (a pointer to a 0-ended text) into a Fortran string.
  function rm_pauli_c_to_string(cptr) result(text)
    type(c_ptr), intent(in) :: cptr
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: i, n
    if (.not. c_associated(cptr)) then
      text = ''
      return
    end if
    call c_f_pointer(cptr, chars, [4096])
    n = 0
    do while (n < 4096)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: text)
    do i = 1, n
      text(i:i) = chars(i)
    end do
  end function rm_pauli_c_to_string

  ! The name of the error kind of a code, for example "size_mismatch".
  function rm_pauli_kind_name(code) result(text)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: text
    text = rm_pauli_c_to_string(rm_pauli_error_kind_name(code))
  end function rm_pauli_kind_name

  ! The name of the argument that an error detail names.
  function rm_pauli_detail_field(detail) result(text)
    type(rm_pauli_error_detail), intent(in) :: detail
    character(len=:), allocatable :: text
    integer :: i, n
    n = 0
    do while (n < 32)
      if (detail%field(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: text)
    do i = 1, n
      text(i:i) = detail%field(i)
    end do
  end function rm_pauli_detail_field

end module ricemath_pauli
