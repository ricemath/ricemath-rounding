function test_replay()
    % TEST_REPLAY Octave replay of every fixture result line of the Rust core.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function path = results_path()
%!  path = getenv('RICEMATH_ROUNDING_RESULTS');
%!  if isempty(path)
%!    error('test_replay:env', 'set RICEMATH_ROUNDING_RESULTS to the fixture results file');
%!  end
%!endfunction

%!function v = parse_i64(s)
%!  neg = s(1) == '-';
%!  s = regexprep(s, '^-', '');
%!  if numel(s) > 9
%!    v = int64(str2double(s(1:end-9))) * int64(1000000000) + int64(str2double(s(end-8:end)));
%!  else
%!    v = int64(str2double(s));
%!  end
%!  if neg
%!    v = -v;
%!  end
%!endfunction

%!function v = parse_item(item, kind, k)
%!  % Item k of an argument list: i = integer, t = text (mode, reading), else a float.
%!  modes = {'half_even', 'half_up', 'half_down', 'up', 'down', 'ceiling', 'floor'};
%!  if item(1) == 'i'
%!    v = parse_i64(item(2:end));
%!  elseif item(1) == 't'
%!    word = char(sscanf(item(2:end), '%2x').');
%!    if any(strcmp(word, modes))
%!      v = find(strcmp(word, modes)) - 1;
%!    else
%!      v = double(strcmp(word, 'shortest'));
%!    end
%!  elseif strcmp(kind, 'f32')
%!    v = typecast(uint8(flipud(sscanf(item, '%2x'))), 'single');
%!  else
%!    v = typecast(uint8(flipud(sscanf(item, '%2x'))), 'double');
%!  end
%!endfunction

%!function args = build_args(name, kind, field)
%!  items = ostrsplit(field, ',');
%!  args = cell(1, numel(items));
%!  for k = 1:numel(items)
%!    args{k} = parse_item(items{k}, kind, k);
%!  end
%!  if ~strcmp(name, 'divide_rounded') && isinteger(args{2})
%!    args{2} = double(args{2});
%!  end
%!endfunction

%!function text = result_text(name, kind, r)
%!  if strcmp(name, 'divide_rounded')
%!    text = ['i' sprintf('%d', r)];
%!  elseif any(strcmp(name, {'write_fixed', 'write_scientific'}))
%!    text = ['t' sprintf('%02x', double(r))];
%!  elseif strcmp(kind, 'f32')
%!    text = num2hex(single(r));
%!  else
%!    text = num2hex(r);
%!  end
%!endfunction

%!function s = show_row(c)
%!  s = sprintf('[%d %s %s]', c{1}, c{2}, c{3});
%!endfunction

%!function [count, ndiff, first, seen] = replay(path)
%!  alias = struct('format_fixed', 'write_fixed', 'format_scientific', 'write_scientific');
%!  fid = fopen(path, 'r');
%!  assert(fid > 0, 'cannot open %s', path);
%!  handles = struct();
%!  count = 0; ndiff = 0; first = {}; seen = {}; declared = -1;
%!  line = fgetl(fid);
%!  while ischar(line)
%!    f = ostrsplit(line, "\t");
%!    if strncmp(line, 'END ', 4)
%!      declared = str2double(strtrim(line(5:end)));
%!    elseif strcmp(f{1}, 'R') && numel(f) == 8
%!      count = count + 1;
%!      name = strtok(f{4}, ':');
%!      if isfield(alias, name)
%!        name = alias.(name);
%!      end
%!      seen{end+1} = name;
%!      args = build_args(name, f{2}, f{5});
%!      if ~isfield(handles, name)
%!        handles.(name) = str2func(['ricemath.rounding.' name]);
%!      end
%!      [r, err] = handles.(name)(args{:});
%!      if isempty(err)
%!        got = {0, result_text(name, f{2}, r), '-'};
%!      else
%!        % A '-' detail field means none: an empty argument, never a hex number.
%!        arg = err.argument;
%!        if isempty(arg)
%!          arg = '-';
%!        end
%!        got = {err.status, '-', arg};
%!      end
%!      want = {str2double(f{7}), f{6}, f{8}};
%!      if ~isequal(got, want)
%!        ndiff = ndiff + 1;
%!        if numel(first) < 10
%!          first{end+1} = sprintf('line %d (%s): got %s want %s', count, name, ...
%!                                 show_row(got), show_row(want));
%!        end
%!      end
%!    end
%!    line = fgetl(fid);
%!  end
%!  fclose(fid);
%!  assert(declared == count, 'END count differs from the R lines');
%!endfunction

%!function test_replay_unset()
%!  old = getenv('RICEMATH_ROUNDING_RESULTS');
%!  setenv('RICEMATH_ROUNDING_RESULTS', '');
%!  unwind_protect
%!    results_path();
%!  unwind_protect_cleanup
%!    setenv('RICEMATH_ROUNDING_RESULTS', old);
%!  end_unwind_protect
%!endfunction

%!error <RICEMATH_ROUNDING_RESULTS> test_replay_unset()

%!test
%! tic;
%! [count, ndiff, first, seen] = replay(results_path());
%! printf('replayed %d lines in %.1f s, %d differences\n', count, toc, ndiff);
%! for k = 1:numel(first)
%!   printf('  %s\n', first{k});
%! end
%! assert(ndiff, 0);
%! assert(count > 0, 'the results file has no R lines');
%! bound = ricemath_rounding_mex('functions');
%! for k = 1:numel(bound)
%!   assert(any(strcmp(seen, bound{k})), 'no R line for %s', bound{k});
%! end
