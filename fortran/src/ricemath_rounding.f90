! Fortran interfaces to capi/include/ricemath_rounding.h.
module ricemath_rounding
  use, intrinsic :: iso_c_binding
  implicit none
  private

  ! C error detail. Text arrays have a final zero byte; success clears all fields.
  type, bind(C), public :: rm_rounding_detail
    integer(c_int32_t) :: kind
    character(kind=c_char) :: argument(32)
    character(kind=c_char) :: reason(80)
  end type

  integer(c_int32_t), parameter, public :: rm_half_even = 0
  integer(c_int32_t), parameter, public :: rm_half_up = 1
  integer(c_int32_t), parameter, public :: rm_half_down = 2
  integer(c_int32_t), parameter, public :: rm_up = 3
  integer(c_int32_t), parameter, public :: rm_down = 4
  integer(c_int32_t), parameter, public :: rm_ceiling = 5
  integer(c_int32_t), parameter, public :: rm_floor = 6
  integer(c_int32_t), parameter, public :: rm_exact = 0
  integer(c_int32_t), parameter, public :: rm_shortest = 1
  integer(c_int32_t), parameter, public :: rm_success = 0
  integer(c_int32_t), parameter, public :: rm_input_error = 1
  integer(c_int32_t), parameter, public :: rm_length_error = 2
  integer(c_int32_t), parameter, public :: rm_overflow = 3
  integer(c_int32_t), parameter, public :: rm_null_pointer = 4
  integer(c_int32_t), parameter, public :: rm_internal_error = 5

  ! Each function returns a status. An error leaves output and needed unchanged.
  ! Example: see test/replay.f90, test/contract.f90 and README.md.
  ! Unsigned C counts use the same 32 bits in integer(c_int32_t).
  ! Use nonnegative counts for ordinary calls. See README.md for the full range.

  public :: rm_rounding_round_decimals
  public :: rm_rounding_round_decimals_f32
  public :: rm_rounding_round_significant
  public :: rm_rounding_round_significant_f32
  public :: rm_rounding_round_to_multiple
  public :: rm_rounding_round_to_multiple_f32
  public :: rm_rounding_write_fixed
  public :: rm_rounding_write_fixed_f32
  public :: rm_rounding_write_scientific
  public :: rm_rounding_write_scientific_f32
  public :: rm_rounding_divide_rounded

  interface
    ! Round x to decimal places; negative places round left of the point.
    ! Returns rm_input_error for bad inputs, rm_overflow if the result does not fit.
    ! Tested examples: test/replay.f90 (repository fixtures).
    function rm_rounding_round_decimals(x, decimals, mode, reading, out, info) &
        bind(C, name="rm_rounding_round_decimals") result(status)
      import
      real(c_double), value :: x
      integer(c_int32_t), value :: decimals
      integer(c_int32_t), value :: mode, reading
      real(c_double), intent(inout) :: out
      type(rm_rounding_detail), intent(out) :: info
      integer(c_int32_t) :: status
    end function

    ! Round x to decimal places; negative places round left of the point.
    ! Returns rm_input_error for bad inputs, rm_overflow if the result does not fit.
    ! Tested examples: test/replay.f90 (repository fixtures).
    function rm_rounding_round_decimals_f32(x, decimals, mode, reading, out, info) &
        bind(C, name="rm_rounding_round_decimals_f32") result(status)
      import
      real(c_float), value :: x
      integer(c_int32_t), value :: decimals
      integer(c_int32_t), value :: mode, reading
      real(c_float), intent(inout) :: out
      type(rm_rounding_detail), intent(out) :: info
      integer(c_int32_t) :: status
    end function

    ! Round x to a positive count of significant figures.
    ! Returns rm_input_error for bad inputs, rm_overflow if the result does not fit.
    ! Tested examples: test/replay.f90 (repository fixtures).
    function rm_rounding_round_significant(x, figures, mode, reading, out, info) &
        bind(C, name="rm_rounding_round_significant") result(status)
      import
      real(c_double), value :: x
      integer(c_int32_t), value :: figures
      integer(c_int32_t), value :: mode, reading
      real(c_double), intent(inout) :: out
      type(rm_rounding_detail), intent(out) :: info
      integer(c_int32_t) :: status
    end function

    ! Round x to a positive count of significant figures.
    ! Returns rm_input_error for bad inputs, rm_overflow if the result does not fit.
    ! Tested examples: test/replay.f90 (repository fixtures).
    function rm_rounding_round_significant_f32(x, figures, mode, reading, out, info) &
        bind(C, name="rm_rounding_round_significant_f32") result(status)
      import
      real(c_float), value :: x
      integer(c_int32_t), value :: figures
      integer(c_int32_t), value :: mode, reading
      real(c_float), intent(inout) :: out
      type(rm_rounding_detail), intent(out) :: info
      integer(c_int32_t) :: status
    end function

    ! Round x to a finite positive step in the same units.
    ! Returns rm_input_error for bad inputs, rm_overflow if the result does not fit.
    ! Tested examples: test/replay.f90 (repository fixtures).
    function rm_rounding_round_to_multiple(x, step, mode, reading, out, info) &
        bind(C, name="rm_rounding_round_to_multiple") result(status)
      import
      real(c_double), value :: x
      real(c_double), value :: step
      integer(c_int32_t), value :: mode, reading
      real(c_double), intent(inout) :: out
      type(rm_rounding_detail), intent(out) :: info
      integer(c_int32_t) :: status
    end function

    ! Round x to a finite positive step in the same units.
    ! Returns rm_input_error for bad inputs, rm_overflow if the result does not fit.
    ! Tested examples: test/replay.f90 (repository fixtures).
    function rm_rounding_round_to_multiple_f32(x, step, mode, reading, out, info) &
        bind(C, name="rm_rounding_round_to_multiple_f32") result(status)
      import
      real(c_float), value :: x
      real(c_float), value :: step
      integer(c_int32_t), value :: mode, reading
      real(c_float), intent(inout) :: out
      type(rm_rounding_detail), intent(out) :: info
      integer(c_int32_t) :: status
    end function

    ! Write fixed ASCII text, with decimals places after the point.
    ! Returns rm_input_error for bad inputs, rm_overflow if the result does not fit.
    ! Returns rm_length_error for a short buffer. A null pointer with zero capacity queries size.
    ! Tested examples: test/replay.f90 (repository fixtures).
    function rm_rounding_write_fixed(x, decimals, mode, reading, out, capacity, needed, info) &
        bind(C, name="rm_rounding_write_fixed") result(status)
      import
      real(c_double), value :: x
      integer(c_int32_t), value :: decimals, mode, reading
      type(c_ptr), value :: out
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(inout) :: needed
      type(rm_rounding_detail), intent(out) :: info
      integer(c_int32_t) :: status
    end function

    ! Write fixed ASCII text, with decimals places after the point.
    ! Returns rm_input_error for bad inputs, rm_overflow if the result does not fit.
    ! Returns rm_length_error for a short buffer. A null pointer with zero capacity queries size.
    ! Tested examples: test/contract.f90 (direct C writer comparison).
    function rm_rounding_write_fixed_f32(x, decimals, mode, reading, out, capacity, needed, info) &
        bind(C, name="rm_rounding_write_fixed_f32") result(status)
      import
      real(c_float), value :: x
      integer(c_int32_t), value :: decimals, mode, reading
      type(c_ptr), value :: out
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(inout) :: needed
      type(rm_rounding_detail), intent(out) :: info
      integer(c_int32_t) :: status
    end function

    ! Write scientific ASCII text, with decimals places after the first digit.
    ! Returns rm_input_error for bad inputs, rm_overflow if the result does not fit.
    ! Returns rm_length_error for a short buffer. A null pointer with zero capacity queries size.
    ! Tested examples: test/replay.f90 (repository fixtures).
    function rm_rounding_write_scientific(x, decimals, mode, reading, out, capacity, needed, info) &
        bind(C, name="rm_rounding_write_scientific") result(status)
      import
      real(c_double), value :: x
      integer(c_int32_t), value :: decimals, mode, reading
      type(c_ptr), value :: out
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(inout) :: needed
      type(rm_rounding_detail), intent(out) :: info
      integer(c_int32_t) :: status
    end function

    ! Write scientific ASCII text, with decimals places after the first digit.
    ! Returns rm_input_error for bad inputs, rm_overflow if the result does not fit.
    ! Returns rm_length_error for a short buffer. A null pointer with zero capacity queries size.
    ! Tested examples: test/contract.f90 (direct C writer comparison).
    function rm_rounding_write_scientific_f32(x, decimals, mode, reading, out, capacity, needed, info) &
        bind(C, name="rm_rounding_write_scientific_f32") result(status)
      import
      real(c_float), value :: x
      integer(c_int32_t), value :: decimals, mode, reading
      type(c_ptr), value :: out
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(inout) :: needed
      type(rm_rounding_detail), intent(out) :: info
      integer(c_int32_t) :: status
    end function

    ! Divide signed 64-bit integers and round the exact quotient; b must not be zero.
    ! Returns rm_input_error for bad inputs, rm_overflow if the result does not fit.
    ! Tested examples: test/replay.f90 (repository fixtures).
    function rm_rounding_divide_rounded(a, b, mode, out, info) &
        bind(C, name="rm_rounding_divide_rounded") result(status)
      import
      integer(c_int64_t), value :: a, b
      integer(c_int32_t), value :: mode
      integer(c_int64_t), intent(inout) :: out
      type(rm_rounding_detail), intent(out) :: info
      integer(c_int32_t) :: status
    end function

  end interface
end module ricemath_rounding
