% EXAMPLE Typical calls of ricemath.rounding and one error in the two-output form.
%
%   Run from the root of the clone, after the MEX file is built:
%   addpath('matlab/src', 'matlab/generated', 'target/matlab'); run('matlab/examples/example.m')
%
%   Copyright (c) 2026 Kevin J. Rice
HALF_EVEN = 0;
HALF_UP = 1;
EXACT = 0;
SHORTEST = 1;

r = ricemath.rounding.round_decimals(2.675, 2, HALF_UP, EXACT);
fprintf('round_decimals exact: %.12g\n', r);
r = ricemath.rounding.round_decimals(2.675, 2, HALF_UP, SHORTEST);
fprintf('round_decimals shortest: %.12g\n', r);
r = ricemath.rounding.round_significant(0.0125, 2, HALF_EVEN, SHORTEST);
fprintf('round_significant: %.12g\n', r);
fprintf('write_fixed: %s\n', ricemath.rounding.write_fixed(1.5, 2, HALF_EVEN, EXACT));
fprintf('divide_rounded: %d\n', ricemath.rounding.divide_rounded(7, 2, HALF_EVEN));

[r, err] = ricemath.rounding.round_decimals(2.5, 2, 9, EXACT);
if ~isempty(err)
    fprintf('error: %s status %d\n', err.kind_name, err.status);
end
