! Replay every row of the repository's exact fixtures through the binding. Then check the
! functions that the fixtures do not cover against other results of the same C library (or the
! C smoke test, capi/tests/smoke.c), and the error paths.
! Run from fortran/. The fixture file is made by tools/oracle.
module replay_text
  use, intrinsic :: iso_c_binding
  use ricemath_cgt
  implicit none
  integer, parameter :: LEN_MAX = 8192
  type :: field_t
    character(len=:), allocatable :: s
  end type field_t
contains
  subroutine split(text, sep, parts)
    character(len=*), intent(in) :: text
    character, intent(in) :: sep
    type(field_t), allocatable, intent(out) :: parts(:)
    integer :: i, first, n

    allocate(parts(count([(text(i:i) == sep, i = 1, len(text))]) + 1))
    first = 1
    n = 0
    do i = 1, len(text) + 1
      if (i <= len(text)) then
        if (text(i:i) /= sep) cycle
      end if
      n = n + 1
      parts(n)%s = text(first:i - 1)
      first = i + 1
    end do
  end subroutine split

  function u64(text) result(v)
    character(len=*), intent(in) :: text
    integer(c_int64_t) :: v
    type(rm_cgt_u128) :: wide
    logical :: ok

    call cgt_unsigned(text, wide, ok)
    if (.not. ok .or. wide%hi /= 0) error stop "bad unsigned number in the fixtures"
    v = wide%lo
  end function u64

  function dec(v) result(text)
    integer(c_int64_t), intent(in) :: v
    character(len=:), allocatable :: text
    character(len=24) :: buffer

    write(buffer, "(i0)") v
    text = trim(buffer)
  end function dec

  function bool_text(v) result(text)
    integer(c_int32_t), intent(in) :: v
    character(len=:), allocatable :: text

    text = "false"
    if (v == 1) text = "true"
  end function bool_text

  function dyadic(text) result(x)
    character(len=*), intent(in) :: text
    type(rm_cgt_dyadic) :: x
    integer :: slash
    integer(c_int64_t) :: d

    slash = index(text, "/")
    if (slash == 0) then
      read(text, *) x%num
    else
      read(text(:slash - 1), *) x%num
      read(text(slash + 1:), *) d
      x%exp = int(trailz(d), c_int32_t)
    end if
  end function dyadic

  function dyadic_text(x) result(text)
    type(rm_cgt_dyadic), intent(in) :: x
    character(len=:), allocatable :: text

    text = dec(x%num)
    if (x%exp /= 0) text = text // "/" // dec(shiftl(1_c_int64_t, x%exp))
  end function dyadic_text

  subroutine u64_list(text, values)
    character(len=*), intent(in) :: text
    integer(c_int64_t), allocatable, intent(out) :: values(:)
    type(field_t), allocatable :: parts(:)
    integer :: i

    if (text == "empty") then
      allocate(values(0))
      return
    end if
    call split(text, ",", parts)
    allocate(values(size(parts)))
    do i = 1, size(parts)
      values(i) = u64(parts(i)%s)
    end do
  end subroutine u64_list

  function list_text(values) result(text)
    integer(c_int32_t), intent(in) :: values(:)
    character(len=:), allocatable :: text
    integer :: i

    text = "empty"
    do i = 1, size(values)
      if (i == 1) then
        text = dec(int(values(i), c_int64_t))
      else
        text = text // "," // dec(int(values(i), c_int64_t))
      end if
    end do
  end function list_text

  function wall_text(wall) result(text)
    type(rm_cgt_dyadic), intent(in) :: wall(:, :)
    character(len=:), allocatable :: text
    integer :: i

    text = ""
    do i = 1, size(wall, 2)
      if (i > 1) text = text // ","
      text = text // dyadic_text(wall(1, i)) // ":" // dyadic_text(wall(2, i))
    end do
  end function wall_text

  function pair_text(p) result(text)
    type(rm_cgt_pair), intent(in) :: p
    character(len=:), allocatable :: text

    text = "none"
    if (p%found == 1) text = cgt_unsigned_text(p%a) // ";" // cgt_unsigned_text(p%b)
  end function pair_text

  ! Call the function of a row. o is the result in the form of the column o.
  subroutine run_row(fn, a, status, detail, o)
    character(len=*), intent(in) :: fn
    type(field_t), intent(in) :: a(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_cgt_error_detail), intent(inout) :: detail
    character(len=:), allocatable, intent(out) :: o
    procedure(rm_cgt_unary), pointer :: unary
    integer(c_int64_t) :: v
    integer(c_int64_t), allocatable :: list(:)
    integer(c_int32_t) :: flag, has_lo, has_hi
    integer(c_int32_t), allocatable :: small(:), out(:)
    logical(c_bool), allocatable :: blue(:)
    integer(c_int8_t), allocatable :: signs(:)
    type(rm_cgt_pair) :: pair
    type(rm_cgt_nim_move) :: move
    type(rm_cgt_period) :: period
    type(rm_cgt_dyadic) :: x, lo, hi
    type(rm_cgt_options) :: options
    type(rm_cgt_thermograph) :: graph
    integer(c_size_t) :: n
    integer :: i

    o = ""
    select case (fn)
    case ("nim_product")
      status = rm_cgt_nim_product(u64(a(1)%s), u64(a(2)%s), v, detail)
      o = cgt_unsigned_text(v)
    case ("nim_square", "nim_inverse", "nim_sqrt", "nim_trace", "nim_order")
      if (fn == "nim_square") unary => rm_cgt_nim_square
      if (fn == "nim_inverse") unary => rm_cgt_nim_inverse
      if (fn == "nim_sqrt") unary => rm_cgt_nim_sqrt
      if (fn == "nim_trace") unary => rm_cgt_nim_trace
      if (fn == "nim_order") unary => rm_cgt_nim_order
      status = unary(u64(a(1)%s), v, detail)
      o = cgt_unsigned_text(v)
    case ("nim_power")
      status = rm_cgt_nim_power(u64(a(1)%s), u64(a(2)%s), v, detail)
      o = cgt_unsigned_text(v)
    case ("wythoff_pair")
      status = rm_cgt_wythoff_pair(u64(a(1)%s), pair, detail)
      o = pair_text(pair)
    case ("is_wythoff_p_position")
      status = rm_cgt_is_wythoff_p_position(u64(a(1)%s), u64(a(2)%s), flag, detail)
      o = bool_text(flag)
    case ("wythoff_winning_move")
      status = rm_cgt_wythoff_winning_move(u64(a(1)%s), u64(a(2)%s), pair, detail)
      o = pair_text(pair)
    case ("nim_winning_move")
      call u64_list(a(1)%s, list)
      status = rm_cgt_nim_winning_move(list, size(list, kind=c_size_t), move, detail)
      o = "none"
      if (move%found == 1) o = dec(int(move%heap, c_int64_t)) // ";" // cgt_unsigned_text(move%size)
    case ("misere_nim_is_p_position")
      call u64_list(a(1)%s, list)
      status = rm_cgt_misere_nim_is_p_position(list, size(list, kind=c_size_t), flag, detail)
      o = bool_text(flag)
    case ("moore_nim_is_p_position")
      call u64_list(a(1)%s, list)
      status = rm_cgt_moore_nim_is_p_position(list, size(list, kind=c_size_t), &
          int(u64(a(2)%s), c_int32_t), flag, detail)
      o = bool_text(flag)
    case ("subtraction_grundy")
      call u64_list(a(1)%s, list)
      small = int(list, c_int32_t)
      allocate(out(u64(a(2)%s)))
      status = rm_cgt_subtraction_grundy(small, size(small, kind=c_size_t), out, &
          size(out, kind=c_size_t), detail)
      o = list_text(out)
    case ("subtraction_period")
      call u64_list(a(1)%s, list)
      small = int(list, c_int32_t)
      status = rm_cgt_subtraction_period(small, size(small, kind=c_size_t), period, detail)
      o = dec(int(period%start, c_int64_t)) // ";" // dec(int(period%period, c_int64_t))
    case ("octal_grundy")
      allocate(out(u64(a(2)%s)))
      status = rm_cgt_octal_grundy(a(1)%s // c_null_char, out, size(out, kind=c_size_t), detail)
      o = list_text(out)
    case ("octal_period")
      allocate(out(u64(a(2)%s)))
      status = rm_cgt_octal_period(a(1)%s // c_null_char, out, size(out, kind=c_size_t), &
          period, detail)
      o = "none"
      if (period%found == 1) o = dec(int(period%start, c_int64_t)) // ";" // dec(int(period%period, c_int64_t))
    case ("birthday")
      status = rm_cgt_birthday(dyadic(a(1)%s), v, detail)
      o = cgt_unsigned_text(v)
    case ("canonical_options")
      status = rm_cgt_canonical_options(dyadic(a(1)%s), options, detail)
      o = "none"
      if (options%has_left == 1) o = dyadic_text(options%left)
      if (options%has_right == 1) then
        o = o // ";" // dyadic_text(options%right)
      else
        o = o // ";none"
      end if
    case ("sign_expansion")
      allocate(signs(u64(a(2)%s)))
      status = rm_cgt_sign_expansion(dyadic(a(1)%s), signs, size(signs, kind=c_size_t), n, detail)
      if (status /= RM_CGT_OK) return
      o = dec(int(n, c_int64_t)) // ";"
      do i = 1, int(n)
        o = o // merge("+", "-", signs(i) > 0)
      end do
    case ("from_sign_expansion")
      n = 0
      if (a(1)%s /= "empty") n = len(a(1)%s, kind=c_size_t)
      ! Any other character becomes 0, which the library rejects.
      signs = [(int(merge(1, merge(-1, 0, a(1)%s(i:i) == "-"), a(1)%s(i:i) == "+"), c_int8_t), &
          i = 1, int(n))]
      status = rm_cgt_from_sign_expansion(signs, n, x, detail)
      o = dyadic_text(x)
    case ("simplest_between")
      has_lo = merge(0, 1, a(1)%s == "none")
      has_hi = merge(0, 1, a(2)%s == "none")
      if (has_lo == 1) lo = dyadic(a(1)%s)
      if (has_hi == 1) hi = dyadic(a(2)%s)
      status = rm_cgt_simplest_between(has_lo, lo, has_hi, hi, x, detail)
      o = dyadic_text(x)
    case ("blue_red_string_value")
      n = 0
      if (a(1)%s /= "empty") n = len(a(1)%s, kind=c_size_t)
      blue = [(logical(a(1)%s(i:i) == "B", c_bool), i = 1, int(n))]
      status = rm_cgt_blue_red_string_value(blue, n, x, detail)
      o = dyadic_text(x)
    case ("green_tree_value")
      call u64_list(a(1)%s, list)
      small = int(list, c_int32_t)
      status = rm_cgt_green_tree_value(small, size(small, kind=c_size_t), v, detail)
      o = cgt_unsigned_text(v)
    case ("thermograph_of_number")
      status = rm_cgt_thermograph_of_number(dyadic(a(1)%s), graph, detail)
      o = dyadic_text(graph%mast) // ";" // dyadic_text(graph%temperature) // ";" // &
          wall_text(graph%left(:, :graph%left_len)) // ";" // &
          wall_text(graph%right(:, :graph%right_len))
    case default
      error stop "a fixture function has no Fortran replay"
    end select
  end subroutine run_row
end module replay_text

program test_replay
  use replay_text
  implicit none
  character(len=LEN_MAX) :: line
  type(field_t), allocatable :: cols(:), args(:)
  type(rm_cgt_error_detail) :: detail
  character(len=:), allocatable :: got, want_field
  integer(c_int32_t) :: status, want
  integer :: unit, io, rows, failures
  logical :: header, row_ok

  open(newunit=unit, file="../tests/fixtures/exact.tsv", status="old", action="read")
  rows = 0
  failures = 0
  header = .true.
  do
    read(unit, "(a)", iostat=io) line
    if (io /= 0) exit
    if (line(1:1) == "#") cycle
    if (header) then
      header = .false.
      cycle
    end if
    call split(trim(line), achar(9), cols)
    ! The general thermograph of a game is not in the C library.
    if (cols(1)%s == "thermograph") cycle
    call split(cols(3)%s, ";", args)
    call run_row(cols(1)%s, args, status, detail, got)
    rows = rows + 1
    if (cols(4)%s == "-") then
      row_ok = status == RM_CGT_OK .and. got == cols(5)%s .and. len(got) == len(cols(5)%s)
    else
      want = RM_CGT_NO_VALUE
      want_field = ""
      if (cols(4)%s /= "NoValue") then
        want = RM_CGT_INVALID_INPUT
        want_field = cols(4)%s(index(cols(4)%s, ":") + 1:)
      end if
      row_ok = cgt_error_kind(status) == want
      if (want_field /= "") row_ok = row_ok .and. cgt_string(detail%field) == want_field
    end if
    if (.not. row_ok) then
      failures = failures + 1
      print *, cols(1)%s, " ", cols(2)%s, ": status ", status, " got ", got
    end if
  end do
  close(unit)
  print "(a, i0, a, i0, a)", "replay: ", rows, " rows, ", failures, " failures"
  if (rows <= 1000 .or. failures /= 0) error stop 1
  call library_checks()

contains

  subroutine library_checks()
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
  end subroutine library_checks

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
end program test_replay
