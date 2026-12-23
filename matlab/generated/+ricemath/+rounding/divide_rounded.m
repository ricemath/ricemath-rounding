function [q, err] = divide_rounded(a, b, mode)
% DIVIDE_ROUNDED Divide two int64 numbers and round the quotient.
%   q = ricemath.rounding.divide_rounded(a, b, mode)
%   [q, err] = ricemath.rounding.divide_rounded(a, b, mode)
%
%   Inputs
%     a: dividend (integer, converted to int64)
%     b: divisor (nonzero integer)
%     mode: integer 0 to 6 (0 nearest even, 1 nearest away, 2 nearest toward zero,
%       3 away from zero, 4 toward zero, 5 toward +Inf, 6 toward -Inf)
%
%   Outputs
%     q: the rounded quotient (int64), shape of the inputs
%     err: with two outputs, [] on success, or a struct (status, kind_name, message,
%       argument, reason) for a C status; then the result is [] and nothing is thrown
%
%   Errors
%     ricemath:rounding:input, :length, :overflow, :null, :internal with the C detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [q, err] = ricemath_rounding_call('divide_rounded', a, b, mode);
    else
        q = ricemath_rounding_call('divide_rounded', a, b, mode);
    end
end
