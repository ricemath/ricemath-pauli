function test_pkg()
    % TEST_PKG Build, install and load the package without repository paths.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given a MEX build, when packaged locally, then only installed functions are used.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! original_path = path();
%! restore_path = onCleanup(@() path(original_path));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! mex_file = which('ricemath_pauli_mex');
%! work = tempname();
%! mkdir(work);
%! remove_work = onCleanup(@() rmdir(work, 's'));
%! archive = build_pkg(work, mex_file);
%! assert(exist(archive, 'file'), 2);
%! [prefix, archprefix] = pkg('prefix');
%! local_list = pkg('local_list');
%! global_list = pkg('global_list');
%! restore_prefix = onCleanup(@() pkg('prefix', prefix, archprefix));
%! restore_local = onCleanup(@() pkg('local_list', local_list));
%! restore_global = onCleanup(@() pkg('global_list', global_list));
%! pkg('prefix', fullfile(work, 'installed'), fullfile(work, 'arch'));
%! pkg('local_list', fullfile(work, 'local_packages'));
%! pkg('global_list', fullfile(work, 'global_packages'));
%! pkg('install', '-local', archive);
%! uninstall = onCleanup(@() pkg('uninstall', '-local', 'ricemath-pauli'));
%! rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
%!         fileparts(mex_file));
%! pkg('load', 'ricemath-pauli');
%! unload = onCleanup(@() pkg('unload', 'ricemath-pauli'));
%! assert(strncmp(which('ricemath_pauli_mex'), work, numel(work)));
%! assert(strncmp(which('ricemath.pauli.words'), work, numel(work)));
%! assert(ricemath.pauli.words(65), 2);
%! assert(ricemath.pauli.version(), '0.1.0');
