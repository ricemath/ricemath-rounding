function out = round_decimals(x, decimals, mode, reading)
% ROUND_DECIMALS Round to a number of decimal places.
%   out = ricemath.rounding.round_decimals(x, decimals, mode, reading)
%
%   Inputs
%     x: real array (double or single; single uses the f32 export)
%     decimals: decimal places (integer, may be negative); a scalar or the size of x
%     mode: integer 0 to 6 (0 nearest even, 1 nearest away, 2 nearest toward zero,
%       3 away from zero, 4 toward zero, 5 toward +Inf, 6 toward -Inf)
%     reading: 0 exact binary value, 1 shortest decimal text
%
%   Outputs
%     out: rounded array, shape of the input, same class as x
%
%   Errors
%     ricemath:rounding:input, :length, :overflow, :null, :internal with the C detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_rounding_call('round_decimals', x, decimals, mode, reading);
end
