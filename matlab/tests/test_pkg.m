function test_pkg()
    % TEST_PKG Octave test: build the package tarball, install it in a temporary prefix, use it.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function restore_state(work, old_prefix, old_list, old_path)
%! % Put the pkg settings and the path back; remove the temporary folder.
%! pkg('prefix', old_prefix);
%! pkg('local_list', old_list);
%! path(old_path);
%! if exist(work, 'dir')
%!   confirm_recursive_rmdir(false, 'local');
%!   rmdir(work, 's');
%! end
%! end

%!test
%! here = fileparts(which('test_pkg'));
%! root = fullfile(here, '..', '..');
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! mex_file = which('ricemath_rounding_mex');
%! assert(~isempty(mex_file));
%! [~, before] = system(sprintf('cd "%s" && find matlab -type f | sort', root));
%! work = tempname();
%! mkdir(work);
%! old_prefix = pkg('prefix');
%! old_list = pkg('local_list');
%! old_path = path();
%! cleanup = onCleanup(@() restore_state(work, old_prefix, old_list, old_path));
%! tarball = build_pkg(fullfile(work, 'out'), mex_file);
%! text = fileread(fullfile(root, 'Cargo.toml'));
%! tok = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(tarball, fullfile(work, 'out', ['ricemath-rounding-' tok{1} '.tar.gz']));
%! assert(exist(tarball, 'file') == 2);
%! mkdir(fullfile(work, 'prefix'));
%! mkdir(fullfile(work, 'arch'));
%! pkg('prefix', fullfile(work, 'prefix'), fullfile(work, 'arch'));
%! pkg('local_list', fullfile(work, 'octave_packages'));
%! pkg('install', '-local', tarball);
%! pkg('load', 'ricemath-rounding');
%! assert(strncmp(which('ricemath_rounding_call'), fullfile(work, 'prefix'), numel(work) + 7));
%! assert(ricemath.rounding.write_fixed(2.675, 2, 1, 1), '2.68');
%! assert(ricemath.rounding.version(), tok{1});
%! pkg('unload', 'ricemath-rounding');
%! pkg('uninstall', 'ricemath-rounding');
%! [~, after] = system(sprintf('cd "%s" && find matlab -type f | sort', root));
%! assert(after, before);
