function test_part1()
    % TEST_PART1 Octave tests of the MEX gateway and the ricemath.rounding wrappers.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected bits come from one run of the Rust core (the C library over it).
%! r = ricemath.rounding.round_decimals(2.675, 2, 1, 0);
%! assert(typecast(r, 'uint64'), uint64(4613194724302557020));

%!test
%! r = ricemath.rounding.round_decimals(2.675, 2, 1, 1);
%! assert(typecast(r, 'uint64'), uint64(4613217242300693873));

%!test
%! r = ricemath.rounding.round_to_multiple(7.3, 0.5, 0, 0);
%! assert(typecast(r, 'uint64'), uint64(4620130267728707584));

%!test
%! assert(ricemath.rounding.write_fixed(2.675, 2, 1, 1), '2.68');
%! assert(ricemath.rounding.write_scientific(1234.5, 2, 0, 0), '1.23e3');
%! assert(ricemath.rounding.divide_rounded(7, 2, 0), int64(4));
%! assert(class(ricemath.rounding.round_significant(single(1.2345), 2, 0, 0)), 'single');

%!test
%! x = [1.25 2.5; 3.5 4.5];
%! r = ricemath.rounding.round_decimals(x, 0, 0, 0);
%! assert(size(r), size(x));
%! assert(r, [1 2; 4 4]);
%! r = ricemath.rounding.round_decimals(x, [0 1; 0 1], 0, 0);
%! assert(size(r), [2 2]);
%! c = ricemath.rounding.write_fixed(x, 1, 0, 0);
%! assert(size(c), [2 2]);
%! assert(iscell(c));

%!error id=ricemath:rounding:input ricemath.rounding.round_decimals(1, 0, 99, 0)
%!error id=ricemath:rounding:input ricemath.rounding.round_decimals(Inf, 0, 0, 0)
%!error id=ricemath:rounding:overflow ricemath.rounding.divide_rounded(intmin('int64'), -1, 0)
%!error id=ricemath:rounding:length ricemath.rounding.round_decimals([1 2 3], [1 2], 0, 0)

%!test
%! text = fileread(fullfile(fileparts(which('test_part1')), '..', '..', 'Cargo.toml'));
%! tok = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.rounding.version(), tok{1});

%!test
%! names = ricemath_rounding_mex('functions');
%! assert(numel(names), 6);
%! for k = 1:numel(names)
%!   assert(exist(['ricemath.rounding.' names{k}]) > 0 || ...
%!          ~isempty(which(['ricemath.rounding.' names{k}])));
%! end
