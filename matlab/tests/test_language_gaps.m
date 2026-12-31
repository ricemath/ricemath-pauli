function test_language_gaps()
    % TEST_LANGUAGE_GAPS Replay basic gate, support and row APIs through public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the assigned C functions, when bindings are listed, then nine wrappers exist.
%! names = {'apply_h', 'apply_s', 'apply_s_dag', 'apply_x', 'apply_y', 'apply_z', ...
%!          'apply_swap', 'support', 'tableau_row'};
%! assert(all(ismember(names, ricemath_pauli_mex('functions'))));
