! Given f32 writers without fixtures, compare their results with direct C calls.
! Given rejected input, check status and unchanged output, then call again.
program contract
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_rounding
  implicit none
  interface
    function reference(x, decimals, mode, reading, scientific, out, capacity, needed, info) &
        bind(C, name='fortran_writer_reference') result(status)
      import
      real(c_float), value :: x
      integer(c_int32_t), value :: decimals, mode, reading, scientific
      type(c_ptr), value :: out
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(inout) :: needed
      type(rm_rounding_detail), intent(out) :: info
      integer(c_int32_t) :: status
    end function
  end interface
  character(kind=c_char), target :: text(4096), expected(4096)
  type(rm_rounding_detail) :: info, expected_info
  integer(c_int32_t) :: status, want, mode, reading, scientific, places
  integer(c_size_t) :: needed, expected_size
  integer(c_int64_t) :: whole
  real(c_float) :: samples(8), x32, value32
  real(c_double) :: value
  integer :: n, p
  integer(c_int32_t), parameter :: counts(4) = [0, 2, 1100, 1101]

  samples = [0.0_c_float, -0.0_c_float, tiny(x32), huge(x32), &
    nearest(1.0_c_float, -1.0_c_float), -nearest(1.0_c_float, 1.0_c_float), &
    ieee_value(x32, ieee_quiet_nan), ieee_value(x32, ieee_positive_inf)]
  do n = 1, size(samples)
    do p = 1, size(counts)
      places = counts(p)
      do mode = 0, 6
        do reading = 0, 1
          do scientific = 0, 1
            text = '?'
            expected = '?'
            needed = 777
            expected_size = needed
            want = reference(samples(n), places, mode, reading, scientific, c_loc(expected), &
              size(expected, kind=c_size_t), expected_size, expected_info)
            if (scientific == 0) then
              status = rm_rounding_write_fixed_f32(samples(n), places, mode, reading, c_loc(text), &
                size(text, kind=c_size_t), needed, info)
            else
              status = rm_rounding_write_scientific_f32(samples(n), places, mode, reading, c_loc(text), &
                size(text, kind=c_size_t), needed, info)
            end if
            call check(status == want .and. needed == expected_size, 'C writer status and size')
            call check(all(text == expected), 'C writer bytes and tail')
            call check(info%kind == expected_info%kind, 'C writer detail kind')
            call check(all(info%argument == expected_info%argument), 'C writer argument')
            call check(all(info%reason == expected_info%reason), 'C writer reason')
          end do
        end do
      end do
    end do
  end do

  ! Size queries succeed; short buffers and invalid inputs leave outputs intact.
  do scientific = 0, 1
    needed = 777
    if (scientific == 0) then
      status = rm_rounding_write_fixed(1.0_c_double, 2, rm_half_even, rm_exact, &
        c_null_ptr, 0_c_size_t, needed, info)
    else
      status = rm_rounding_write_scientific(1.0_c_double, 2, rm_half_even, rm_exact, &
        c_null_ptr, 0_c_size_t, needed, info)
    end if
    call check(status == rm_success .and. needed > 0, 'size query')
    text = '?'
    expected_size = needed
    if (scientific == 0) then
      status = rm_rounding_write_fixed(1.0_c_double, 2, rm_half_even, rm_exact, &
        c_loc(text), needed-1, needed, info)
    else
      status = rm_rounding_write_scientific(1.0_c_double, 2, rm_half_even, rm_exact, &
        c_loc(text), needed-1, needed, info)
    end if
    call check(status == rm_length_error .and. needed == expected_size, 'short buffer status')
    call check(all(text == '?'), 'short buffer unchanged')
  end do
  status = rm_rounding_write_fixed(1.0_c_double, 2, rm_half_even, rm_exact, &
    c_null_ptr, 1_c_size_t, needed, info)
  call check(status == rm_null_pointer, 'null buffer with capacity')
  value = 777
  status = rm_rounding_round_decimals(1.0_c_double, 0, -1, rm_exact, value, info)
  call check(status == rm_input_error .and. info%argument(1) == 'm', 'invalid mode')
  call check(transfer(value, 0_c_int64_t) == transfer(777.0_c_double, 0_c_int64_t), 'unchanged scalar')
  status = rm_rounding_round_decimals(1.0_c_double, 0, rm_half_even, -1, value, info)
  call check(status == rm_input_error .and. info%argument(1) == 'r', 'invalid reading')
  whole = 777
  status = rm_rounding_divide_rounded(1_c_int64_t, 0_c_int64_t, rm_half_even, whole, info)
  call check(status == rm_input_error .and. whole == 777, 'zero divisor')
  status = rm_rounding_divide_rounded(-huge(whole)-1, -1_c_int64_t, rm_half_even, whole, info)
  call check(status == rm_overflow .and. whole == 777, 'integer overflow')
  ! The full unsigned figures range is available as a 32-bit pattern.
  status = rm_rounding_round_significant(1.0_c_double, not(0_c_int32_t), rm_half_even, rm_exact, value, info)
  call check(status == rm_success, 'unsigned figures')
  status = rm_rounding_round_significant_f32(1.0_c_float, not(0_c_int32_t), &
    rm_half_even, rm_exact, value32, info)
  call check(status == rm_success, 'unsigned figures f32')
  status = rm_rounding_divide_rounded(1_c_int64_t, 1_c_int64_t, rm_half_even, whole, info)
  call check(status == rm_success .and. whole == 1, 'valid call after errors')
  print '(A)', 'Fortran: C writer comparison and error recovery passed'
contains
  subroutine check(ok, message)
    logical, intent(in) :: ok
    character(*), intent(in) :: message
    if (.not. ok) then
      print *, message
      error stop 1
    end if
  end subroutine
end program
