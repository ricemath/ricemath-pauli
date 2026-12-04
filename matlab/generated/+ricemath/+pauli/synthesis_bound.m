function varargout = synthesis_bound(value)
% SYNTHESIS_BOUND Call the C library synthesis_bound function.
% Usage: result = ricemath.pauli.synthesis_bound(value)
% Inputs: real arrays of qubit counts.
% Outputs: exact integer counts or codes; input array shape is preserved.
% Two outputs return C errors in err; one output throws ricemath:pauli:<kind>.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_pauli_call('synthesis_bound', value);
end
