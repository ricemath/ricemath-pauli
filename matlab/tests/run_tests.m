function failures = run_tests()
    % RUN_TESTS Run all Octave binding tests; return the number of failed tests.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        path = fullfile(files(index).folder, files(index).name);
        [passed, total] = test(path, 'quiet');
        if passed < total
            % Name the failing file and its counts, then rerun it verbosely for the messages.
            printf('FAILED: %s: %d of %d tests passed\n', path, passed, total);
            test(path, 'verbose');
        end
        failures = failures + total - passed;
    end
end
