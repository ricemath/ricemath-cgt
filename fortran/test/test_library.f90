! Functions that the fixtures do not cover: compare with other results of the same C library
! or with the C smoke test of the repository (capi/tests/smoke.c). Also the error paths.
program test_library
  use, intrinsic :: iso_c_binding
  use ricemath_cgt
  implicit none
  type(rm_cgt_error_detail) :: detail
  type(rm_cgt_u128) :: w, inv, one
  type(rm_cgt_nim_move) :: move
  integer(c_int64_t) :: a, b, v, g, e, base, x, heaps(4)
  integer(c_int32_t) :: flag, values(2), edges(6)
  logical :: ok

  do a = 1, 60
    do b = 1, 20
      call good(rm_cgt_nim_product(a, b, v))
      call good(rm_cgt_nim_product_128(a, 0_c_int64_t, b, 0_c_int64_t, w))
      call check(w%lo == v .and. w%hi == 0, "nim_product_128")
    end do
    call good(rm_cgt_nim_square(a, v))
    call good(rm_cgt_nim_square_128(a, 0_c_int64_t, w))
    call check(w%lo == v .and. w%hi == 0, "nim_square_128")
    call good(rm_cgt_nim_power(a, 5_c_int64_t, v))
    call good(rm_cgt_nim_power_128(a, 0_c_int64_t, 5_c_int64_t, 0_c_int64_t, w))
    call check(w%lo == v .and. w%hi == 0, "nim_power_128")
    call good(rm_cgt_nim_inverse(a, v))
    call good(rm_cgt_nim_inverse_128(a, 0_c_int64_t, w))
    call check(w%lo == v .and. w%hi == 0, "nim_inverse_128")
    call good(rm_cgt_nim_order(a, v))
    call good(rm_cgt_nim_is_primitive(a, flag))
    call check((flag == 1) .eqv. (v == -1), "nim_is_primitive")
  end do

  ! 2^128 - 1: all bits set.
  call cgt_unsigned("340282366920938463463374607431768211455", one, ok)
  call check(ok .and. one%lo == -1 .and. one%hi == -1, "read 2^128 - 1")
  call check(cgt_unsigned_text(one%lo, one%hi) == "340282366920938463463374607431768211455", &
      "write 2^128 - 1")
  call check(cgt_unsigned_text(-1_c_int64_t) == "18446744073709551615", "write 2^64 - 1")
  call cgt_unsigned("340282366920938463463374607431768211456", w, ok)
  call check(.not. ok, "2^128 does not fit")
  call cgt_unsigned("-1", w, ok)
  call check(.not. ok, "a sign is not a digit")
  call cgt_unsigned("", w, ok)
  call check(.not. ok, "empty text")
  call good(rm_cgt_nim_inverse_128(one%lo, one%hi, inv))
  call good(rm_cgt_nim_product_128(one%lo, one%hi, inv%lo, inv%hi, w))
  call check(w%lo == 1 .and. w%hi == 0, "128-bit inverse")

  ! Small nimbers lie in small subfields, so look for a primitive element among large ones.
  base = shiftl(1_c_int64_t, 40)
  flag = 0
  do while (flag == 0)
    base = base + 1
    call good(rm_cgt_nim_is_primitive(base, flag))
  end do
  do a = 1, 5
    call good(rm_cgt_nim_discrete_log(base, a, e))
    call good(rm_cgt_nim_power(base, e, v))
    call check(v == a, "nim_discrete_log")
  end do

  heaps = [3, 5, 6, 7]
  x = 0
  do a = 1, 4
    call good(rm_cgt_lasker_nim_grundy(heaps(a), g))
    x = ieor(x, g)
  end do
  call good(rm_cgt_lasker_nim_is_p_position(heaps, 4_c_size_t, flag))
  call check((flag == 1) .eqv. (x == 0), "lasker_nim_is_p_position")
  call good(rm_cgt_lasker_nim_grundy(3_c_int64_t, g))
  call check(g == 4, "lasker_nim_grundy")

  heaps(1:2) = [3, 5]
  call good(rm_cgt_staircase_nim_winning_move(heaps, 2_c_size_t, move))
  call check(move%found == 1, "staircase_nim_winning_move")
  call good(rm_cgt_hex_grundy("0.1" // c_null_char, values, 2_c_size_t))
  call check(values(2) == 1, "hex_grundy")

  edges = [0, 1, 1, 2, 2, 0]
  call good(rm_cgt_green_graph_value(edges, 6_c_size_t, v))
  call check(v == 1, "green_graph_value")

  ! Rejected input gives a status; the program goes on.
  v = 77
  call check(rm_cgt_green_graph_value(edges, 5_c_size_t, v, detail) == 257, "odd edge count")
  call check(v == 77, "no output on error")
  call check(cgt_error_kind(257_c_int32_t) == RM_CGT_INVALID_INPUT, "error kind")
  call check(cgt_error_kind_name(257_c_int32_t) /= "", "error kind name")
  call check(index(cgt_error_message(257_c_int32_t, detail), cgt_string(detail%field)) > 0, &
      "error message")
  call check(rm_cgt_nim_inverse(0_c_int64_t, v) /= RM_CGT_OK, "inverse of 0, no detail")
  call check(rm_cgt_nim_inverse_128(0_c_int64_t, 0_c_int64_t, w, detail) /= RM_CGT_OK, &
      "128-bit inverse of 0")
  call check(rm_cgt_nim_discrete_log(0_c_int64_t, 1_c_int64_t, v) /= RM_CGT_OK, "log base 0")
  call check(rm_cgt_hex_grundy("x" // c_null_char, values, 2_c_size_t) /= RM_CGT_OK, "bad code")
  call good(rm_cgt_nim_product(2_c_int64_t, 3_c_int64_t, v, detail))
  call check(v == 1 .and. detail%code == 0, "detail is cleared on success")
  call check(cgt_version() /= "", "version")
  print *, "library: ok"

contains

  subroutine good(status)
    integer(c_int32_t), intent(in) :: status

    call check(status == RM_CGT_OK, "status is not OK")
  end subroutine good

  subroutine check(condition, what)
    logical, intent(in) :: condition
    character(len=*), intent(in) :: what

    if (condition) return
    print *, "FAIL ", what
    error stop 1
  end subroutine check
end program test_library
