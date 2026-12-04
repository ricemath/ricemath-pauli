function varargout = words(value) % One output throws; two return err.
% WORDS Call the C library words function.
% Usage: result = ricemath.pauli.words(value)
% Inputs: real arrays of qubit counts.
% Outputs: exact integer counts or codes; input array shape is preserved.
% Errors: ricemath:pauli:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_pauli_call('words', value);
end
