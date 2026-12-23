function out = write_scientific(x, decimals, mode, reading)
% WRITE_SCIENTIFIC Write scientific text with an exponent after e.
%   out = ricemath.rounding.write_scientific(x, decimals, mode, reading)
%
%   Inputs
%     x: real array (double or single; single uses the f32 export)
%     decimals: places after the point (integer); a scalar or the size of x
%     mode: integer 0 to 6 (0 nearest even, 1 nearest away, 2 nearest toward zero,
%       3 away from zero, 4 toward zero, 5 toward +Inf, 6 toward -Inf)
%     reading: 0 exact binary value, 1 shortest decimal text
%
%   Outputs
%     out: cell array of char (a char row for scalar input), shape of the inputs
%
%   Errors
%     ricemath:rounding:input, :length, :overflow, :null, :internal with the C detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_rounding_call('write_scientific', x, decimals, mode, reading);
end
