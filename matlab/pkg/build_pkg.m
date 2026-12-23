function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG Build the Octave package tarball ricemath-rounding-<version>.tar.gz.
    %   tarball = build_pkg(out_dir, mex_file) copies the MATLAB files, the MEX file, the
    %   DESCRIPTION, an INDEX and the licence files into a staging folder under out_dir,
    %   and writes the tarball in out_dir. It never writes into the source tree.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = fullfile(here, '..', '..');
    desc = fileread(fullfile(here, 'DESCRIPTION'));
    tok = regexp(desc, 'Version:\s*(\S+)', 'tokens', 'once');
    version = tok{1};
    if ~exist(mex_file, 'file')
        error('build_pkg:mex', 'MEX file not found: %s', mex_file);
    end
    pkg_name = 'ricemath-rounding';
    stage_root = fullfile(out_dir, 'stage');
    stage = fullfile(stage_root, pkg_name);
    inst = fullfile(stage, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(here, 'DESCRIPTION'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), stage);
    copyfile(fullfile(root, 'LICENSE-APACHE'), stage);
    % Octave needs a file named COPYING; it holds the MIT licence text.
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    write_index(stage, root);
    tar_file = fullfile(out_dir, [pkg_name '-' version '.tar']);
    tar(tar_file, pkg_name, stage_root);
    gzip(tar_file, out_dir);
    delete(tar_file);
    tarball = fullfile(out_dir, [pkg_name '-' version '.tar.gz']);
end

function write_index(stage, root)
    % WRITE_INDEX Write the INDEX file from the function list of the generator.
    script = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, text] = system(sprintf('python3 -I "%s" --list', script));
    if status ~= 0
        error('build_pkg:list', 'the function list failed: %s', text);
    end
    names = strsplit(strtrim(text), "\n");
    lines = {'ricemath-rounding >> Rounding', 'Rounding'};
    for k = 1:numel(names)
        lines{end + 1} = ['  ricemath.rounding.' strtrim(names{k})]; %#ok<AGROW>
    end
    lines{end + 1} = '  ricemath.rounding.version';
    fid = fopen(fullfile(stage, 'INDEX'), 'w');
    fprintf(fid, '%s\n', lines{:});
    fclose(fid);
end
