function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a binary Octave package outside the repository.
    % The supplied MEX must be built for the Octave and platform that will load it.
    % Copyright (c) 2026 Kevin J. Rice
    location = make_absolute_filename(mfilename('fullpath'));
    root = canonicalize_file_name(fileparts(fileparts(fileparts(location))));
    if ~ischar(out_dir) || isempty(out_dir) || size(out_dir, 1) ~= 1
        error('ricemath:pauli:package', 'out_dir must be a nonempty directory path.');
    end
    out_dir = resolved_path(out_dir);
    if strcmp(out_dir, root) || strncmp(out_dir, [root, filesep()], numel(root) + 1)
        error('ricemath:pauli:package', 'out_dir must be outside the repository.');
    end
    mex_file = canonicalize_file_name(mex_file);
    if isempty(mex_file) || exist(mex_file, 'file') ~= 3
        error('ricemath:pauli:package', 'mex_file must name an existing MEX file.');
    end
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    manifest = fileread(fullfile(root, 'Cargo.toml'));
    crate_version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, crate_version{1}), 'Package and Cargo versions differ.');
    if ~exist(out_dir, 'dir')
        [ok, message] = mkdir(out_dir);
        assert(ok, message);
    end
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    name = ['ricemath-pauli-', version{1}];
    package = fullfile(staging, name);
    mkdir(package);
    copyfile(fullfile(root, 'matlab', 'src'), fullfile(package, 'inst'));
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), ...
             fullfile(package, 'inst', '+ricemath'));
    copyfile(mex_file, fullfile(package, 'inst', ['ricemath_pauli_mex.', mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    command = sprintf('python3 -I %s --list', shell_quote(generator));
    [status, names] = system(command);
    assert(status == 0, 'Cannot list MATLAB bindings.');
    file = fopen(fullfile(package, 'INDEX'), 'w');
    assert(file >= 0, 'Cannot write package INDEX.');
    close_index = onCleanup(@() fclose(file));
    fprintf(file, 'ricemath-pauli >> Exact Pauli strings and Clifford tableaux\n');
    fprintf(file, 'C library bindings\n');
    for entry = strsplit(strtrim(names))
        fprintf(file, '  ricemath.pauli.%s\n', entry{1});
    end
    clear close_index;
    archive = fullfile(out_dir, [name, '.tar.gz']);
    command = sprintf('tar -czf %s -C %s %s', shell_quote(archive), ...
                      shell_quote(staging), shell_quote(name));
    [status, output] = system(command);
    assert(status == 0, output);
end

function path = resolved_path(path)
    % Resolve existing ancestors too, so a symlink cannot direct staging into the tree.
    path = make_absolute_filename(path);
    existing = canonicalize_file_name(path);
    if ~isempty(existing)
        path = existing;
    else
        [parent, name, extension] = fileparts(path);
        path = fullfile(resolved_path(parent), [name, extension]);
    end
end

function quoted = shell_quote(value)
    quoted = ['''', strrep(value, '''', '''"''"'''), ''''];
end
