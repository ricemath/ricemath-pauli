function test_pkg()
    % TEST_PKG Exercise package state in an isolated Octave process.
    % Copyright (c) 2026 Kevin J. Rice
    location = make_absolute_filename(mfilename('fullpath'));
    root = canonicalize_file_name(fileparts(fileparts(fileparts(location))));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = fullfile(root, 'target', 'matlab', ['ricemath_pauli_mex.', mexext()]);
    work = outside_work_dir(root);
    mkdir(work);
    cleanup = onCleanup(@() remove_package(work));
    destination = fullfile(work, 'package output');
    archive = build_pkg(destination, mex_file);
    assert(exist(archive, 'file'), 2);
    assert(numel(dir(destination)), 3, 'Only the archive remains after staging.');
    pkg('prefix', fullfile(work, 'installed'), fullfile(work, 'arch'));
    pkg('local_list', fullfile(work, 'local_packages'));
    pkg('global_list', fullfile(work, 'global_packages'));
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-pauli');
    assert(strncmp(which('ricemath_pauli_mex'), work, numel(work)));
    assert(strncmp(which('ricemath.pauli.words'), work, numel(work)));
    assert(ricemath.pauli.words(65), 2);
    [unused, name, extension] = fileparts(archive);
    assert([name, extension], ['ricemath-pauli-', ricemath.pauli.version(), '.tar.gz']);
end

function work = outside_work_dir(root)
    % Pick a scratch directory outside the repository, even when TMPDIR is inside it.
    work = tempname();
    % Compare real paths: TMPDIR may reach the repository through a link or a relative path.
    [parent, leaf] = fileparts(work);
    real_parent = canonicalize_file_name(parent);
    if isempty(real_parent)
        real_parent = make_absolute_filename(parent);
    end
    work = fullfile(real_parent, leaf);
    if strncmp(work, [root, filesep()], numel(root) + 1) || strcmp(work, root)
        candidates = {'/tmp', '/var/tmp', getenv('HOME')};
        for index = 1:numel(candidates)
            base = candidates{index};
            if isempty(base) || ~exist(base, 'dir')
                continue
            end
            base = canonicalize_file_name(base);
            if ~strncmp(base, root, numel(root))
                [unused, leaf] = fileparts(work);
                work = fullfile(base, ['pkg_', leaf]);
                return
            end
        end
        error('test_pkg:scratch', 'No scratch directory outside the repository.');
    end
end

function remove_package(work)
    if exist(fullfile(work, 'local_packages'), 'file')
        installed = pkg('list', 'ricemath-pauli');
        if ~isempty(installed)
            pkg('unload', 'ricemath-pauli');
            pkg('uninstall', '-local', 'ricemath-pauli');
            assert(isempty(pkg('list', 'ricemath-pauli')));
        end
    end
    rmdir(work, 's');
end

%!test
%! % Given a MEX build, when installed without repo paths, then the package works.
%! location = make_absolute_filename(which('test_pkg'));
%! root = canonicalize_file_name(fileparts(fileparts(fileparts(location))));
%! code = sprintf(['addpath(''%s''); try; test_pkg(); catch problem; ' ...
%!                 'disp(problem.message); exit(1); end; exit(0);'], ...
%!                strrep(fullfile(root, 'matlab', 'tests'), '''', ''''''));
%! quoted = ['''', strrep(code, '''', '''"''"'''), ''''];
%! command = ['octave --no-gui --no-window-system --norc --quiet --eval ', quoted];
%! [status, output] = system(command);
%! assert(status == 0, output);

%!test
%! % Given checkout destinations, when staging is requested, then it fails before writing.
%! location = make_absolute_filename(which('test_pkg'));
%! root = canonicalize_file_name(fileparts(fileparts(fileparts(location))));
%! original_path = path();
%! cleanup = onCleanup(@() path(original_path));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! for destination = {root, fullfile(root, 'matlab', 'must-not-create')}
%!     caught = false;
%!     try
%!         build_pkg(destination{1}, which('ricemath_pauli_mex'));
%!     catch problem
%!         caught = strcmp(problem.identifier, 'ricemath:pauli:package');
%!         assert(~isempty(strfind(problem.message, 'outside the repository')));
%!     end
%!     assert(caught);
%! end
%! assert(~exist(fullfile(root, 'matlab', 'must-not-create'), 'dir'));
