! Given the repository fixtures, calls through Fortran must match each result.
program replay
  use, intrinsic :: iso_c_binding
  use ricemath_rounding
  implicit none
  character(8192) :: line, cols(5), args(5)
  character(512) :: fixture
  character(12), parameter :: modes(7) = [character(12) :: &
    'half_even', 'half_up', 'half_down', 'up', 'down', 'ceiling', 'floor']
  character(kind=c_char), target :: text(4096)
  type(rm_rounding_detail) :: info
  integer :: unit, ios, row, k, j
  integer(c_int32_t) :: status, mode, reading, precision, want_status
  integer(c_int64_t) :: a, b, whole, want_whole
  integer(c_size_t) :: needed
  real(c_double) :: x, step, value, want
  real(c_float) :: x32, step32, value32, want32

  call get_command_argument(1, fixture)
  if (len_trim(fixture) == 0) fixture = '../tests/fixtures/values.tsv'
  open(newunit=unit, file=trim(fixture), status='old', action='read')
  read(unit, '(A)') line
  read(unit, '(A)') line
  row = 0
  do
    read(unit, '(A)', iostat=ios) line
    if (ios < 0) exit
    call check(ios == 0, 'fixture read')
    if (len_trim(line) == 0) cycle
    row = row + 1
    call split(trim(line), achar(9), cols)
    call split(trim(cols(2)), ';', args)
    want_status = 0
    select case (trim(cols(3)))
    case ('input')
      want_status = 1
    case ('overflow')
      want_status = 3
    case ('')
    case default
      error stop 'unknown fixture error'
    end select
    text = '?'
    needed = 0
    value = 0
    value32 = 0
    whole = 0
    if (trim(cols(1)) == 'divide_rounded') then
      read(args(1), *) a
      read(args(2), *) b
      mode = mode_code(args(3))
      status = rm_rounding_divide_rounded(a, b, mode, whole, info)
    else if (index(cols(1), 'format_') == 1) then
      read(args(1), *) x
      read(args(2), *) precision
      mode = mode_code(args(3))
      reading = reading_code(args(4))
      if (trim(cols(1)) == 'format_fixed') then
        status = rm_rounding_write_fixed(x, precision, mode, reading, &
          c_loc(text), size(text, kind=c_size_t), needed, info)
      else
        status = rm_rounding_write_scientific(x, precision, mode, reading, &
          c_loc(text), size(text, kind=c_size_t), needed, info)
      end if
    else
      read(args(2), *) x
      x32 = real(x, c_float)
      mode = mode_code(args(4))
      reading = reading_code(args(5))
      if (trim(cols(1)) == 'round_to_multiple') then
        read(args(3), *) step
        step32 = real(step, c_float)
        if (trim(args(1)) == 'f32') then
          status = rm_rounding_round_to_multiple_f32(x32, step32, mode, reading, value32, info)
        else
          status = rm_rounding_round_to_multiple(x, step, mode, reading, value, info)
        end if
      else
        read(args(3), *) precision
        select case (trim(cols(1)))
        case ('round_decimals')
          if (trim(args(1)) == 'f32') then
            status = rm_rounding_round_decimals_f32(x32, precision, mode, reading, value32, info)
          else
            status = rm_rounding_round_decimals(x, precision, mode, reading, value, info)
          end if
        case ('round_significant')
          if (trim(args(1)) == 'f32') then
            status = rm_rounding_round_significant_f32(x32, precision, mode, reading, value32, info)
          else
            status = rm_rounding_round_significant(x, precision, mode, reading, value, info)
          end if
        case default
          error stop 'unknown fixture function'
        end select
      end if
    end if
    call check(status == want_status, 'fixture status')
    call check(info%kind == status, 'detail kind')
    if (status /= 0) then
      call check(info%argument(1) /= c_null_char .and. info%reason(1) /= c_null_char, 'error detail')
      cycle
    end if
    call check(all(info%argument == c_null_char) .and. all(info%reason == c_null_char), 'success detail')
    if (trim(cols(1)) == 'divide_rounded') then
      read(cols(4), *) want_whole
      call check(whole == want_whole, 'integer result')
    else if (index(cols(1), 'format_') == 1) then
      call check(needed == len_trim(cols(4)), 'text size')
      do j = 1, int(needed)
        call check(text(j) == cols(4)(j:j), 'text result')
      end do
      call check(all(text(int(needed)+1:) == '?'), 'text tail')
    else if (trim(args(1)) == 'f32') then
      read(cols(4), *) want
      want32 = real(want, c_float)
      call check(transfer(value32, 0_c_int32_t) == transfer(want32, 0_c_int32_t), 'f32 result bits')
    else
      read(cols(4), *) want
      call check(transfer(value, 0_c_int64_t) == transfer(want, 0_c_int64_t), 'f64 result bits')
    end if
  end do
  close(unit)
  call check(row > 0, 'nonempty fixtures')
  print '(A,I0,A)', 'Fortran: ', row, ' fixture rows passed'
contains
  subroutine split(input, delimiter, parts)
    character(*), intent(in) :: input, delimiter
    character(*), intent(out) :: parts(:)
    integer :: start, pos, n
    parts = ''
    start = 1
    do n = 1, size(parts)
      pos = index(input(start:), delimiter)
      if (pos == 0) then
        parts(n) = input(start:)
        return
      end if
      parts(n) = input(start:start+pos-2)
      start = start + pos
    end do
  end subroutine
  function mode_code(name) result(code)
    character(*), intent(in) :: name
    integer(c_int32_t) :: code
    do k = 1, size(modes)
      if (trim(name) == trim(modes(k))) then
        code = int(k-1, c_int32_t)
        return
      end if
    end do
    error stop 'unknown fixture mode'
  end function
  function reading_code(name) result(code)
    character(*), intent(in) :: name
    integer(c_int32_t) :: code
    select case(trim(name))
    case('exact')
      code = 0
    case('shortest')
      code = 1
    case default
      error stop 'unknown fixture reading'
    end select
  end function
  subroutine check(ok, message)
    logical, intent(in) :: ok
    character(*), intent(in) :: message
    if (.not. ok) then
      print *, 'row ', row, ': ', trim(message), ': ', trim(line)
      error stop 1
    end if
  end subroutine
end program
