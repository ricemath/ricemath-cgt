program demo
  use, intrinsic :: iso_c_binding
  use ricemath_cgt
  implicit none
  integer(c_int64_t) :: product, inverse, heaps(3)
  type(rm_cgt_nim_move) :: move
  type(rm_cgt_error_detail) :: detail
  integer(c_int32_t) :: status

  status = rm_cgt_nim_product(5_c_int64_t, 6_c_int64_t, product, detail)
  if (status /= RM_CGT_OK) error stop cgt_error_message(status, detail)
  print "(a, a)", "nim product of 5 and 6: ", cgt_unsigned_text(product)

  heaps = [3, 4, 5]
  status = rm_cgt_nim_winning_move(heaps, size(heaps, kind=c_size_t), move, detail)
  if (status /= RM_CGT_OK) error stop cgt_error_message(status, detail)
  if (move%found == 1) then
    print "(a, i0, a, a)", "winning move: heap ", move%heap, " to size ", &
        cgt_unsigned_text(move%size)
  end if

  status = rm_cgt_nim_inverse(0_c_int64_t, inverse, detail)
  if (status /= RM_CGT_OK) print "(a)", cgt_error_message(status, detail)
end program demo
