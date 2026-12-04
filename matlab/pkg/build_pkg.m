function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage an Octave package under out_dir and write its tarball.
    % Copyright (c) 2026 Kevin J. Rice
    root = repo_root();
    version = crate_version(root);
    check_description(root, version);
    assert_outside(root, out_dir);
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    stage = fullfile(out_dir, ['ricemath-cgt-', version]);
    mkdir(stage);
    mkdir(fullfile(stage, 'inst'));
    copyfile(fullfile(root, 'matlab', 'src'), fullfile(stage, 'src'));
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), ...
             fullfile(stage, 'inst', '+ricemath'));
    copyfile(mex_file, fullfile(stage, 'inst', 'ricemath_cgt_mex.mex'));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), ...
             fullfile(stage, 'DESCRIPTION'));
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'LICENSE-MIT'));
    copyfile(fullfile(root, 'LICENSE-APACHE'), fullfile(stage, 'LICENSE-APACHE'));
    % Octave pkg install requires the filename COPYING; the text is the MIT licence.
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    write_index(root, stage);
    archive = write_archive(out_dir, version);
end

function root = repo_root()
    % The repository root is two directories above this file.
    here = fileparts(mfilename('fullpath'));
    root = canonicalize_file_name(fullfile(here, '..', '..'));
end

function version = crate_version(root)
    % The package version is the first version field of Cargo.toml.
    text = fileread(fullfile(root, 'Cargo.toml'));
    tokens = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
    version = tokens{1};
end

function check_description(root, version)
    % DESCRIPTION must match the crate version and the MIT copyright line.
    text = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    notice = copyright_line(fileread(fullfile(root, 'LICENSE-MIT')));
    require_line(text, 'Name: ricemath-cgt');
    require_line(text, ['Version: ', version]);
    require_line(text, ['Author: ', notice]);
    require_line(text, ['Maintainer: ', notice]);
    require_line(text, 'License: MIT OR Apache-2.0');
    require_line(text, 'Depends: octave (>= 8.0.0)');
end

function notice = copyright_line(text)
    % The copyright line of LICENSE-MIT is the package author string.
    lines = strsplit(text, '\n');
    notice = '';
    for index = 1:numel(lines)
        if ~isempty(strfind(lines{index}, 'Copyright'))
            notice = strtrim(lines{index});
            return
        end
    end
    error('ricemath:cgt:invalid_input', 'LICENSE-MIT has no copyright line');
end

function require_line(text, line)
    % Reject a DESCRIPTION that dropped a required field.
    if isempty(strfind(text, line))
        error('ricemath:cgt:invalid_input', 'DESCRIPTION missing %s', line);
    end
end

function assert_outside(root, out_dir)
    % A package write must stay outside the repository tree.
    parent = out_dir;
    if ~exist(parent, 'dir')
        parent = fileparts(out_dir);
    end
    place = canonicalize_file_name(parent);
    base = canonicalize_file_name(root);
    head = [base, filesep];
    inside = strcmp(place, base) || strncmp(place, head, numel(head));
    if inside
        error('ricemath:cgt:invalid_input', 'out_dir is inside the tree');
    end
end

function write_index(root, stage)
    % INDEX names are the generator --list, one qualified name per line.
    command = sprintf('python3 -I ''%s'' --list', ...
                      fullfile(root, 'tools', 'matlab', 'gen_mex.py'));
    [status, text] = system(command);
    if status ~= 0
        error('ricemath:cgt:invalid_input', '%s', strtrim(text));
    end
    names = strsplit(strtrim(text));
    fid = fopen(fullfile(stage, 'INDEX'), 'w');
    if fid < 0
        error('ricemath:cgt:invalid_input', 'INDEX could not be written');
    end
    fprintf(fid, 'ricemath-cgt >> Combinatorial game theory\n');
    fprintf(fid, 'Functions\n');
    for index = 1:numel(names)
        fprintf(fid, ' ricemath.cgt.%s\n', names{index});
    end
    fclose(fid);
end

function archive = write_archive(out_dir, version)
    % The tarball holds one directory, the form pkg install accepts.
    name = ['ricemath-cgt-', version];
    archive = fullfile(out_dir, [name, '.tar.gz']);
    command = sprintf('tar -czf ''%s'' -C ''%s'' ''%s''', archive, out_dir, name);
    [status, message] = system(command);
    if status ~= 0
        error('ricemath:cgt:invalid_input', '%s', strtrim(message));
    end
end
