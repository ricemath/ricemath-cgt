! Replay every row of the repository's exact fixtures through the binding.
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

  function size_text(v) result(text)
    integer(c_size_t), intent(in) :: v
    character(len=:), allocatable :: text

    text = dec(int(v, c_int64_t))
  end function size_text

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
    integer(c_int64_t) :: v
    integer(c_int32_t) :: flag
    integer(c_int64_t), allocatable :: list(:)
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
    integer(c_int32_t) :: has_lo, has_hi
    integer :: i

    o = ""
    select case (fn)
    case ("nim_product")
      status = rm_cgt_nim_product(u64(a(1)%s), u64(a(2)%s), v, detail)
      o = cgt_unsigned_text(v)
    case ("nim_square")
      status = rm_cgt_nim_square(u64(a(1)%s), v, detail)
      o = cgt_unsigned_text(v)
    case ("nim_power")
      status = rm_cgt_nim_power(u64(a(1)%s), u64(a(2)%s), v, detail)
      o = cgt_unsigned_text(v)
    case ("nim_inverse")
      status = rm_cgt_nim_inverse(u64(a(1)%s), v, detail)
      o = cgt_unsigned_text(v)
    case ("nim_sqrt")
      status = rm_cgt_nim_sqrt(u64(a(1)%s), v, detail)
      o = cgt_unsigned_text(v)
    case ("nim_trace")
      status = rm_cgt_nim_trace(u64(a(1)%s), v, detail)
      o = cgt_unsigned_text(v)
    case ("nim_order")
      status = rm_cgt_nim_order(u64(a(1)%s), v, detail)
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
      if (move%found == 1) o = size_text(move%heap) // ";" // cgt_unsigned_text(move%size)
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
      o = size_text(period%start) // ";" // size_text(period%period)
    case ("octal_grundy")
      allocate(out(u64(a(2)%s)))
      status = rm_cgt_octal_grundy(a(1)%s // c_null_char, out, size(out, kind=c_size_t), detail)
      o = list_text(out)
    case ("octal_period")
      allocate(out(u64(a(2)%s)))
      status = rm_cgt_octal_period(a(1)%s // c_null_char, out, size(out, kind=c_size_t), &
          period, detail)
      o = "none"
      if (period%found == 1) o = size_text(period%start) // ";" // size_text(period%period)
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
      o = size_text(n) // ";"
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
  logical :: header, good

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
      good = status == RM_CGT_OK .and. got == cols(5)%s .and. len(got) == len(cols(5)%s)
    else
      want = RM_CGT_NO_VALUE
      want_field = ""
      if (cols(4)%s /= "NoValue") then
        want = RM_CGT_INVALID_INPUT
        want_field = cols(4)%s(index(cols(4)%s, ":") + 1:)
      end if
      good = cgt_error_kind(status) == want
      if (want_field /= "") good = good .and. cgt_string(detail%field) == want_field
    end if
    if (.not. good) then
      failures = failures + 1
      print *, cols(1)%s, " ", cols(2)%s, ": status ", status, " got ", got
    end if
  end do
  close(unit)
  print "(a, i0, a, i0, a)", "replay: ", rows, " rows, ", failures, " failures"
  if (rows <= 1000 .or. failures /= 0) error stop 1
end program test_replay
