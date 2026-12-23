function [out, err] = round_significant(x, figures, mode, reading)
% ROUND_SIGNIFICANT Round to a number of significant figures.
%   out = ricemath.rounding.round_significant(x, figures, mode, reading)
%   [out, err] = ricemath.rounding.round_significant(x, figures, mode, reading)
%
%   Inputs
%     x: real array (double or single; single uses the f32 export)
%     figures: significant figures (positive integer); a scalar or the size of x
%     mode: integer 0 to 6 (0 nearest even, 1 nearest away, 2 nearest toward zero,
%       3 away from zero, 4 toward zero, 5 toward +Inf, 6 toward -Inf)
%     reading: 0 exact binary value, 1 shortest decimal text
%
%   Outputs
%     out: rounded array, shape of the input, same class as x
%     err: with two outputs, [] on success, or a struct (status, kind_name, message,
%       argument, reason) for a C status; then the result is [] and nothing is thrown
%
%   Errors
%     ricemath:rounding:input, :length, :overflow, :null, :internal with the C detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [out, err] = ricemath_rounding_call('round_significant', x, figures, mode, reading);
    else
        out = ricemath_rounding_call('round_significant', x, figures, mode, reading);
    end
end
