! SPDX-License-Identifier: MIT OR Apache-2.0
!> Fortran binding of the ricemath-cgt C library (capi/include/ricemath_cgt.h).
!>
!> Fortran has no unsigned integers. A C uint64_t is an integer(c_int64_t) with the same
!> bits, and a C uint32_t is an integer(c_int32_t) with the same bits. Use cgt_unsigned and
!> cgt_unsigned_text for values above the signed range.
module ricemath_cgt
  use, intrinsic :: iso_c_binding, only: c_associated, c_bool, c_char, c_double, &
      c_f_pointer, c_int8_t, c_int32_t, c_int64_t, c_null_char, c_ptr, c_size_t
  implicit none
  private

  integer(c_int32_t), parameter, public :: RM_CGT_OK = 0
  integer(c_int32_t), parameter, public :: RM_CGT_INVALID_INPUT = 1
  integer(c_int32_t), parameter, public :: RM_CGT_NO_VALUE = 2
  integer(c_int32_t), parameter, public :: RM_CGT_NULL_POINTER = 3
  integer(c_int32_t), parameter, public :: RM_CGT_PANIC = 4
  integer(c_int32_t), parameter, public :: RM_CGT_UNKNOWN_ERROR = 5
  integer(c_int32_t), parameter, public :: RM_CGT_DETAIL_EXPECTED = 1
  integer(c_int32_t), parameter, public :: RM_CGT_DETAIL_FOUND = 2
  integer(c_int32_t), parameter, public :: RM_CGT_DETAIL_INDEX = 4
  integer(c_int32_t), parameter, public :: RM_CGT_DETAIL_EXPECTED_VALUE = 8
  integer(c_int32_t), parameter, public :: RM_CGT_DETAIL_FOUND_VALUE = 16
  integer(c_size_t), parameter, public :: RM_CGT_MAX_POINTS = 32

  type, bind(c), public :: rm_cgt_error_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0
    real(c_double) :: found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type rm_cgt_error_detail

  type, bind(c), public :: rm_cgt_dyadic
    integer(c_int64_t) :: num = 0
    integer(c_int32_t) :: exp = 0
  end type rm_cgt_dyadic

  type, bind(c), public :: rm_cgt_u128
    integer(c_int64_t) :: lo = 0
    integer(c_int64_t) :: hi = 0
  end type rm_cgt_u128

  type, bind(c), public :: rm_cgt_pair
    integer(c_int32_t) :: found = 0
    integer(c_int64_t) :: a = 0
    integer(c_int64_t) :: b = 0
  end type rm_cgt_pair

  type, bind(c), public :: rm_cgt_nim_move
    integer(c_int32_t) :: found = 0
    integer(c_size_t) :: heap = 0
    integer(c_int64_t) :: size = 0
  end type rm_cgt_nim_move

  type, bind(c), public :: rm_cgt_period
    integer(c_int32_t) :: found = 0
    integer(c_size_t) :: start = 0
    integer(c_size_t) :: period = 0
  end type rm_cgt_period

  type, bind(c), public :: rm_cgt_options
    integer(c_int32_t) :: has_left = 0
    integer(c_int32_t) :: has_right = 0
    type(rm_cgt_dyadic) :: left
    type(rm_cgt_dyadic) :: right
  end type rm_cgt_options

  !> The walls are left(part, point): part 1 is the temperature, part 2 the value.
  type, bind(c), public :: rm_cgt_thermograph
    type(rm_cgt_dyadic) :: mast
    type(rm_cgt_dyadic) :: temperature
    integer(c_size_t) :: left_len = 0
    integer(c_size_t) :: right_len = 0
    type(rm_cgt_dyadic) :: left(2, RM_CGT_MAX_POINTS)
    type(rm_cgt_dyadic) :: right(2, RM_CGT_MAX_POINTS)
  end type rm_cgt_thermograph

  public :: rm_cgt_nim_product, rm_cgt_nim_square, rm_cgt_nim_power, rm_cgt_nim_inverse, &
      rm_cgt_nim_sqrt, rm_cgt_nim_trace, rm_cgt_nim_order, rm_cgt_wythoff_pair, &
      rm_cgt_is_wythoff_p_position, rm_cgt_wythoff_winning_move, rm_cgt_birthday, &
      rm_cgt_nim_winning_move, rm_cgt_misere_nim_is_p_position, &
      rm_cgt_moore_nim_is_p_position, rm_cgt_subtraction_grundy, &
      rm_cgt_subtraction_period, rm_cgt_octal_grundy, rm_cgt_octal_period, &
      rm_cgt_blue_red_string_value, rm_cgt_green_tree_value, rm_cgt_simplest_between, &
      rm_cgt_sign_expansion, rm_cgt_from_sign_expansion, rm_cgt_canonical_options, &
      rm_cgt_thermograph_of_number, rm_cgt_green_graph_value, rm_cgt_nim_discrete_log, &
      rm_cgt_nim_is_primitive, rm_cgt_nim_product_128, rm_cgt_nim_square_128, &
      rm_cgt_nim_power_128, rm_cgt_nim_inverse_128, rm_cgt_staircase_nim_winning_move, &
      rm_cgt_lasker_nim_grundy, rm_cgt_lasker_nim_is_p_position, rm_cgt_hex_grundy
  public :: cgt_error_kind, cgt_error_kind_name, cgt_version, cgt_error_message
  public :: cgt_string, cgt_unsigned, cgt_unsigned_text

  interface
    function rm_cgt_nim_product(a, b, out, detail) &
        bind(c, name="rm_cgt_nim_product") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_error_detail
      integer(c_int64_t), value :: a
      integer(c_int64_t), value :: b
      integer(c_int64_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_nim_product
    function rm_cgt_nim_square(a, out, detail) &
        bind(c, name="rm_cgt_nim_square") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_error_detail
      integer(c_int64_t), value :: a
      integer(c_int64_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_nim_square
    function rm_cgt_nim_power(a, e, out, detail) &
        bind(c, name="rm_cgt_nim_power") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_error_detail
      integer(c_int64_t), value :: a
      integer(c_int64_t), value :: e
      integer(c_int64_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_nim_power
    function rm_cgt_nim_inverse(a, out, detail) &
        bind(c, name="rm_cgt_nim_inverse") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_error_detail
      integer(c_int64_t), value :: a
      integer(c_int64_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_nim_inverse
    function rm_cgt_nim_sqrt(a, out, detail) &
        bind(c, name="rm_cgt_nim_sqrt") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_error_detail
      integer(c_int64_t), value :: a
      integer(c_int64_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_nim_sqrt
    function rm_cgt_nim_trace(a, out, detail) &
        bind(c, name="rm_cgt_nim_trace") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_error_detail
      integer(c_int64_t), value :: a
      integer(c_int64_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_nim_trace
    function rm_cgt_nim_order(a, out, detail) &
        bind(c, name="rm_cgt_nim_order") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_error_detail
      integer(c_int64_t), value :: a
      integer(c_int64_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_nim_order
    function rm_cgt_wythoff_pair(k, out, detail) &
        bind(c, name="rm_cgt_wythoff_pair") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_pair, rm_cgt_error_detail
      integer(c_int64_t), value :: k
      type(rm_cgt_pair), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_wythoff_pair
    function rm_cgt_is_wythoff_p_position(a, b, out, detail) &
        bind(c, name="rm_cgt_is_wythoff_p_position") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_error_detail
      integer(c_int64_t), value :: a
      integer(c_int64_t), value :: b
      integer(c_int32_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_is_wythoff_p_position
    function rm_cgt_wythoff_winning_move(a, b, out, detail) &
        bind(c, name="rm_cgt_wythoff_winning_move") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_pair, rm_cgt_error_detail
      integer(c_int64_t), value :: a
      integer(c_int64_t), value :: b
      type(rm_cgt_pair), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_wythoff_winning_move
    function rm_cgt_birthday(x, out, detail) &
        bind(c, name="rm_cgt_birthday") result(status)
      import :: c_int32_t, rm_cgt_dyadic, c_int64_t, rm_cgt_error_detail
      type(rm_cgt_dyadic), intent(in) :: x
      integer(c_int64_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_birthday
    function rm_cgt_nim_winning_move(heaps, heaps_len, out, detail) &
        bind(c, name="rm_cgt_nim_winning_move") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, rm_cgt_nim_move, rm_cgt_error_detail
      integer(c_int64_t), intent(in) :: heaps(*)
      integer(c_size_t), value :: heaps_len
      type(rm_cgt_nim_move), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_nim_winning_move
    function rm_cgt_misere_nim_is_p_position(heaps, heaps_len, out, detail) &
        bind(c, name="rm_cgt_misere_nim_is_p_position") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, rm_cgt_error_detail
      integer(c_int64_t), intent(in) :: heaps(*)
      integer(c_size_t), value :: heaps_len
      integer(c_int32_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_misere_nim_is_p_position
    function rm_cgt_moore_nim_is_p_position(heaps, heaps_len, k, out, detail) &
        bind(c, name="rm_cgt_moore_nim_is_p_position") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, rm_cgt_error_detail
      integer(c_int64_t), intent(in) :: heaps(*)
      integer(c_size_t), value :: heaps_len
      integer(c_int32_t), value :: k
      integer(c_int32_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_moore_nim_is_p_position
    function rm_cgt_subtraction_grundy(moves, set_len, out, out_len, detail) &
        bind(c, name="rm_cgt_subtraction_grundy") result(status)
      import :: c_int32_t, c_size_t, rm_cgt_error_detail
      integer(c_int32_t), intent(in) :: moves(*)
      integer(c_size_t), value :: set_len
      integer(c_int32_t), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_subtraction_grundy
    function rm_cgt_subtraction_period(moves, set_len, out, detail) &
        bind(c, name="rm_cgt_subtraction_period") result(status)
      import :: c_int32_t, c_size_t, rm_cgt_period, rm_cgt_error_detail
      integer(c_int32_t), intent(in) :: moves(*)
      integer(c_size_t), value :: set_len
      type(rm_cgt_period), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_subtraction_period
    function rm_cgt_octal_grundy(code, out, out_len, detail) &
        bind(c, name="rm_cgt_octal_grundy") result(status)
      import :: c_int32_t, c_char, c_size_t, rm_cgt_error_detail
      character(kind=c_char), intent(in) :: code(*)
      integer(c_int32_t), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_octal_grundy
    function rm_cgt_octal_period(code, out, out_len, period, detail) &
        bind(c, name="rm_cgt_octal_period") result(status)
      import :: c_int32_t, c_char, c_size_t, rm_cgt_period, rm_cgt_error_detail
      character(kind=c_char), intent(in) :: code(*)
      integer(c_int32_t), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_cgt_period), intent(inout) :: period
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_octal_period
    function rm_cgt_blue_red_string_value(blue, blue_len, out, detail) &
        bind(c, name="rm_cgt_blue_red_string_value") result(status)
      import :: c_int32_t, c_bool, c_size_t, rm_cgt_dyadic, rm_cgt_error_detail
      logical(c_bool), intent(in) :: blue(*)
      integer(c_size_t), value :: blue_len
      type(rm_cgt_dyadic), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_blue_red_string_value
    function rm_cgt_green_tree_value(parent, parent_len, out, detail) &
        bind(c, name="rm_cgt_green_tree_value") result(status)
      import :: c_int32_t, c_size_t, c_int64_t, rm_cgt_error_detail
      integer(c_int32_t), intent(in) :: parent(*)
      integer(c_size_t), value :: parent_len
      integer(c_int64_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_green_tree_value
    function rm_cgt_simplest_between(has_lo, lo, has_hi, hi, out, detail) &
        bind(c, name="rm_cgt_simplest_between") result(status)
      import :: c_int32_t, rm_cgt_dyadic, rm_cgt_error_detail
      integer(c_int32_t), value :: has_lo
      type(rm_cgt_dyadic), intent(in) :: lo
      integer(c_int32_t), value :: has_hi
      type(rm_cgt_dyadic), intent(in) :: hi
      type(rm_cgt_dyadic), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_simplest_between
    function rm_cgt_sign_expansion(x, out, out_len, length, detail) &
        bind(c, name="rm_cgt_sign_expansion") result(status)
      import :: c_int32_t, rm_cgt_dyadic, c_int8_t, c_size_t, rm_cgt_error_detail
      type(rm_cgt_dyadic), intent(in) :: x
      integer(c_int8_t), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(inout) :: length
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_sign_expansion
    function rm_cgt_from_sign_expansion(signs, signs_len, out, detail) &
        bind(c, name="rm_cgt_from_sign_expansion") result(status)
      import :: c_int32_t, c_int8_t, c_size_t, rm_cgt_dyadic, rm_cgt_error_detail
      integer(c_int8_t), intent(in) :: signs(*)
      integer(c_size_t), value :: signs_len
      type(rm_cgt_dyadic), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_from_sign_expansion
    function rm_cgt_canonical_options(x, out, detail) &
        bind(c, name="rm_cgt_canonical_options") result(status)
      import :: c_int32_t, rm_cgt_dyadic, rm_cgt_options, rm_cgt_error_detail
      type(rm_cgt_dyadic), intent(in) :: x
      type(rm_cgt_options), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_canonical_options
    function rm_cgt_thermograph_of_number(x, out, detail) &
        bind(c, name="rm_cgt_thermograph_of_number") result(status)
      import :: c_int32_t, rm_cgt_dyadic, rm_cgt_thermograph, rm_cgt_error_detail
      type(rm_cgt_dyadic), intent(in) :: x
      type(rm_cgt_thermograph), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_thermograph_of_number
    function rm_cgt_green_graph_value(edges, edges_len, out, detail) &
        bind(c, name="rm_cgt_green_graph_value") result(status)
      import :: c_int32_t, c_size_t, c_int64_t, rm_cgt_error_detail
      integer(c_int32_t), intent(in) :: edges(*)
      integer(c_size_t), value :: edges_len
      integer(c_int64_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_green_graph_value
    function rm_cgt_nim_discrete_log(base, a, out, detail) &
        bind(c, name="rm_cgt_nim_discrete_log") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_error_detail
      integer(c_int64_t), value :: base
      integer(c_int64_t), value :: a
      integer(c_int64_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_nim_discrete_log
    function rm_cgt_nim_is_primitive(a, out, detail) &
        bind(c, name="rm_cgt_nim_is_primitive") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_error_detail
      integer(c_int64_t), value :: a
      integer(c_int32_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_nim_is_primitive
    function rm_cgt_nim_product_128(a_lo, a_hi, b_lo, b_hi, out, detail) &
        bind(c, name="rm_cgt_nim_product_128") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_u128, rm_cgt_error_detail
      integer(c_int64_t), value :: a_lo
      integer(c_int64_t), value :: a_hi
      integer(c_int64_t), value :: b_lo
      integer(c_int64_t), value :: b_hi
      type(rm_cgt_u128), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_nim_product_128
    function rm_cgt_nim_square_128(a_lo, a_hi, out, detail) &
        bind(c, name="rm_cgt_nim_square_128") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_u128, rm_cgt_error_detail
      integer(c_int64_t), value :: a_lo
      integer(c_int64_t), value :: a_hi
      type(rm_cgt_u128), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_nim_square_128
    function rm_cgt_nim_power_128(a_lo, a_hi, e_lo, e_hi, out, detail) &
        bind(c, name="rm_cgt_nim_power_128") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_u128, rm_cgt_error_detail
      integer(c_int64_t), value :: a_lo
      integer(c_int64_t), value :: a_hi
      integer(c_int64_t), value :: e_lo
      integer(c_int64_t), value :: e_hi
      type(rm_cgt_u128), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_nim_power_128
    function rm_cgt_nim_inverse_128(a_lo, a_hi, out, detail) &
        bind(c, name="rm_cgt_nim_inverse_128") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_u128, rm_cgt_error_detail
      integer(c_int64_t), value :: a_lo
      integer(c_int64_t), value :: a_hi
      type(rm_cgt_u128), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_nim_inverse_128
    function rm_cgt_staircase_nim_winning_move(coins, coins_len, out, detail) &
        bind(c, name="rm_cgt_staircase_nim_winning_move") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, rm_cgt_nim_move, rm_cgt_error_detail
      integer(c_int64_t), intent(in) :: coins(*)
      integer(c_size_t), value :: coins_len
      type(rm_cgt_nim_move), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_staircase_nim_winning_move
    function rm_cgt_lasker_nim_grundy(n, out, detail) &
        bind(c, name="rm_cgt_lasker_nim_grundy") result(status)
      import :: c_int32_t, c_int64_t, rm_cgt_error_detail
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_lasker_nim_grundy
    function rm_cgt_lasker_nim_is_p_position(heaps, heaps_len, out, detail) &
        bind(c, name="rm_cgt_lasker_nim_is_p_position") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, rm_cgt_error_detail
      integer(c_int64_t), intent(in) :: heaps(*)
      integer(c_size_t), value :: heaps_len
      integer(c_int32_t), intent(inout) :: out
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_lasker_nim_is_p_position
    function rm_cgt_hex_grundy(code, out, out_len, detail) &
        bind(c, name="rm_cgt_hex_grundy") result(status)
      import :: c_int32_t, c_char, c_size_t, rm_cgt_error_detail
      character(kind=c_char), intent(in) :: code(*)
      integer(c_int32_t), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_cgt_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: status
    end function rm_cgt_hex_grundy

    function cgt_error_kind(code) bind(c, name="rm_cgt_error_kind") result(kind)
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function cgt_error_kind

    function c_error_kind_name(code) bind(c, name="rm_cgt_error_kind_name") result(text)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: text
    end function c_error_kind_name

    function c_version() bind(c, name="rm_cgt_version") result(text)
      import :: c_ptr
      type(c_ptr) :: text
    end function c_version

    pure function c_strlen(text) bind(c, name="strlen") result(length)
      import :: c_ptr, c_size_t
      type(c_ptr), value :: text
      integer(c_size_t) :: length
    end function c_strlen
  end interface

contains

  !> The characters of a zero-terminated C array, such as detail%field or detail%reason.
  pure function cgt_string(chars) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: text
    integer :: i

    text = ""
    do i = 1, size(chars)
      if (chars(i) == c_null_char) exit
      text = text // chars(i)
    end do
  end function cgt_string

  function from_pointer(pointer) result(text)
    type(c_ptr), intent(in) :: pointer
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)

    text = ""
    if (.not. c_associated(pointer)) return
    call c_f_pointer(pointer, chars, [c_strlen(pointer)])
    text = cgt_string(chars)
  end function from_pointer

  !> The name of the kind of a status, such as "invalid input".
  function cgt_error_kind_name(code) result(text)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: text

    text = from_pointer(c_error_kind_name(code))
  end function cgt_error_kind_name

  !> The version of the C library.
  function cgt_version() result(text)
    character(len=:), allocatable :: text

    text = from_pointer(c_version())
  end function cgt_version

  !> One line that describes a status and its detail.
  function cgt_error_message(status, detail) result(text)
    integer(c_int32_t), intent(in) :: status
    type(rm_cgt_error_detail), intent(in) :: detail
    character(len=:), allocatable :: text

    text = cgt_error_kind_name(status)
    if (status == RM_CGT_OK) return
    text = text // ": " // cgt_string(detail%field) // ": " // cgt_string(detail%reason)
  end function cgt_error_message

  !> Read an unsigned decimal number of up to 128 bits. ok is false when the text is empty,
  !> has a character that is not a digit, or does not fit.
  pure subroutine cgt_unsigned(text, value, ok)
    character(len=*), intent(in) :: text
    type(rm_cgt_u128), intent(out) :: value
    logical, intent(out) :: ok
    integer(c_int64_t) :: limb(4), carry
    integer :: i, k

    limb = 0
    ok = len_trim(text) > 0
    do i = 1, len_trim(text)
      carry = index("0123456789", text(i:i)) - 1
      ok = ok .and. carry >= 0
      if (.not. ok) return
      do k = 1, 4
        carry = carry + 10_c_int64_t * limb(k)
        limb(k) = iand(carry, int(z"FFFFFFFF", c_int64_t))
        carry = shiftr(carry, 32)
      end do
      ok = carry == 0
    end do
    value%lo = ior(limb(1), shiftl(limb(2), 32))
    value%hi = ior(limb(3), shiftl(limb(4), 32))
  end subroutine cgt_unsigned

  !> Write the 128-bit value hi * 2^64 + lo as unsigned decimal text. Omit hi for 64 bits.
  pure function cgt_unsigned_text(lo, hi) result(text)
    integer(c_int64_t), intent(in) :: lo
    integer(c_int64_t), intent(in), optional :: hi
    character(len=:), allocatable :: text
    integer(c_int64_t) :: limb(4), rest, part
    integer :: k

    limb = 0
    limb(1) = iand(lo, int(z"FFFFFFFF", c_int64_t))
    limb(2) = shiftr(lo, 32)
    if (present(hi)) then
      limb(3) = iand(hi, int(z"FFFFFFFF", c_int64_t))
      limb(4) = shiftr(hi, 32)
    end if
    text = ""
    do
      rest = 0
      do k = 4, 1, -1
        part = ior(shiftl(rest, 32), limb(k))
        limb(k) = part / 10
        rest = mod(part, 10_c_int64_t)
      end do
      text = achar(48 + int(rest)) // text
      if (all(limb == 0)) exit
    end do
  end function cgt_unsigned_text

end module ricemath_cgt
