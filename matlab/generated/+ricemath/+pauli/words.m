function varargout = words(value)
% WORDS Call the C library words function.
% Usage: result = ricemath.pauli.words(value)
% Inputs: real arrays of qubit counts.
% Outputs: exact integer counts or codes; input array shape is preserved.
% Two outputs return C errors in err; one output throws ricemath:pauli:<kind>.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_pauli_call('words', value);
end
