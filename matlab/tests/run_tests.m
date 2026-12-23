function nfail = run_tests()
    % RUN_TESTS Run test() on every matlab/tests/test_*.m file; return the failure count.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    nfail = 0;
    for k = 1:numel(files)
        [~, base] = fileparts(files(k).name);
        [n, nmax] = test(base, 'quiet');
        printf('%s: %d of %d passed\n', base, n, nmax);
        nfail = nfail + (nmax - n);
    end
end
