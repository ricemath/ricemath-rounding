function test_errors()
    % TEST_ERRORS Octave tests of the two output error form of ricemath.rounding.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % overflow, the kind that the fixtures hold: both forms
%! try
%!   ricemath.rounding.round_decimals(0.5, -309, 3, 0);
%!   assert(false, 'no error thrown');
%! catch caught
%!   assert(caught.identifier, 'ricemath:rounding:overflow');
%! end
%! [r, err] = ricemath.rounding.round_decimals(0.5, -309, 3, 0);
%! assert(r, []);
%! assert(err.status, 3);
%! assert(err.kind_name, 'overflow');
%! assert(err.argument, 'round_decimals');
%! assert(~isempty(err.message) && ~isempty(err.reason));

%!test
%! [r, err] = ricemath.rounding.divide_rounded(intmin('int64'), -1, 0);
%! assert(r, []);
%! assert(err.status, 3);
%! assert(err.kind_name, 'overflow');

%!test
%! [r, err] = ricemath.rounding.round_significant(1.5, 0, 99, 0);
%! assert(r, []);
%! assert(err.kind_name, 'input');
%! assert(err.status, 1);
%! assert(ischar(err.argument) && ~isempty(err.argument));
%! assert(strcmp(err.message(1:numel(err.argument)), err.argument));

%!test
%! [r, err] = ricemath.rounding.round_decimals(Inf, 0, 0, 0);
%! assert(r, []);
%! assert(err.status, 1);

%!error id=ricemath:rounding:input ricemath.rounding.round_decimals(1, 0, 99, 0)

%!test
%! [r, err] = ricemath.rounding.round_decimals(2.675, 2, 1, 0);
%! assert(err, []);
%! assert(typecast(r, 'uint64'), uint64(4613194724302557020));
%! [t, err] = ricemath.rounding.write_fixed(2.675, 2, 1, 1);
%! assert(t, '2.68');
%! assert(err, []);

%!test
%! % an error that is not a C status still throws in the two output form
%! fail = false;
%! try
%!   [r, err] = ricemath.rounding.round_decimals('a', 0, 0, 0);
%! catch
%!   fail = true;
%! end
%! assert(fail);
