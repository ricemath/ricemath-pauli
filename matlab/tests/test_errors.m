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
%! assert(err.status, 1);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'n');
%! assert(err.reason, 'the number of qubits must be 1 to MAX_QUBITS');
%! assert(err.message, 'invalid input n: the number of qubits must be 1 to MAX_QUBITS');
