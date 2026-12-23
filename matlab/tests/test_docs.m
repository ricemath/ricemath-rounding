function test_docs()
    % TEST_DOCS Octave tests: docs/matlab.md matches matlab/examples/example.m.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function lines = fenced_block(doc, first)
%! % The lines of the code fence that starts at line index first (the fence line itself).
%! lines = {};
%! k = first + 1;
%! while k <= numel(doc) && ~strncmp(doc{k}, '```', 3)
%!   lines{end + 1} = doc{k};
%!   k = k + 1;
%! end
%! end

%!function root = repo_root()
%! root = fullfile(fileparts(which('test_docs')), '..', '..');
%! end

%!function doc = read_lines(file)
%! doc = strsplit(fileread(file), "\n", 'CollapseDelimiters', false);
%! end

%!test
%! % The output of the example equals the text block after the marker.
%! root = repo_root();
%! addpath(fullfile(root, 'matlab', 'examples'));
%! doc = read_lines(fullfile(root, 'docs', 'matlab.md'));
%! mark = find(strcmp(doc, '<!-- expected output of matlab/examples/example.m -->'));
%! assert(numel(mark), 1);
%! assert(doc{mark + 1}, '```text');
%! want = fenced_block(doc, mark + 1);
%! got = strsplit(strtrim(evalc('example')), "\n");
%! for k = 1:max(numel(want), numel(got))
%!   w = ''; g = '';
%!   if k <= numel(want), w = want{k}; end
%!   if k <= numel(got), g = got{k}; end
%!   if ~strcmp(w, g)
%!     error('docs/matlab.md output line %d differs: document "%s", example "%s"', ...
%!           mark + 1 + k, w, g);
%!   end
%! end

%!test
%! % The matlab block of the Example section equals the script.
%! root = repo_root();
%! doc = read_lines(fullfile(root, 'docs', 'matlab.md'));
%! script = read_lines(fullfile(root, 'matlab', 'examples', 'example.m'));
%! script = script(1:end - 1);   % the text ends with a newline
%! start = find(strcmp(doc, '```matlab') & strncmp([doc(2:end), {''}], '% EXAMPLE', 9));
%! assert(numel(start), 1);
%! block = fenced_block(doc, start);
%! assert(numel(block), numel(script));
%! for k = 1:numel(script)
%!   if ~strcmp(block{k}, script{k})
%!     error('docs/matlab.md line %d differs from example.m line %d: "%s"', ...
%!           start + k, k, block{k});
%!   end
%! end

%!test
%! % The document names every function of the generator list, and the version function.
%! root = repo_root();
%! text = fileread(fullfile(root, 'docs', 'matlab.md'));
%! [status, out] = system(sprintf('python3 -I "%s" --list', ...
%!                                fullfile(root, 'tools', 'matlab', 'gen_mex.py')));
%! assert(status, 0);
%! names = strsplit(strtrim(out), "\n");
%! assert(numel(names), 6);
%! for k = 1:numel(names)
%!   assert(~isempty(strfind(text, ['### `' names{k} '`'])), names{k});
%!   assert(~isempty(strfind(text, ['ricemath.rounding.' names{k}])), names{k});
%! end
