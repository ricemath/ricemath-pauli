function test_errors()
    % TEST_ERRORS Check the public two-output error contract.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given valid input, when two outputs are requested, then err is empty.
%! [result, err] = ricemath.pauli.words(65);
%! assert(result, 2);
%! assert(isempty(err));

%!test
%! % Given a C error, when two outputs are requested, then details replace a throw.
%! [result, err] = ricemath.pauli.tableau_bits_len(0);
%! assert(isempty(result));
%! assert(err.status, 257);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'n');
%! assert(err.reason, 'the number of qubits must be 1 to MAX_QUBITS');
%! assert(err.message, 'invalid input n: the number of qubits must be 1 to MAX_QUBITS');

%!test
%! % Given core error kinds supported by bindings, both output forms agree.
%! cases = {@() ricemath.pauli.tableau_bits_len(0), ...
%!          @() ricemath.pauli.is_symplectic(1, uint64([])), ...
%!          @() ricemath.pauli.synthesize(struct('n', 1, 'bits', uint64(zeros(4, 1)), ...
%!                                             'signs', uint64(0)))};
%! kinds = {'invalid_input', 'size_mismatch', 'not_symplectic'};
%! for index = 1:numel(cases)
%!     [result, err] = cases{index}();
%!     assert(isempty(result)); assert(err.kind_name, kinds{index});
%!     if index == 2
%!         assert(err.expected, 4); assert(err.found, 0); assert(err.field, 'bits');
%!     end
%!     try
%!         result = cases{index}();
%!         error('test:missing', 'Expected a core error');
%!     catch problem
%!         assert(problem.identifier, ['ricemath:pauli:', err.kind_name]);
%!         assert(problem.message, err.message);
%!     end
%! end
