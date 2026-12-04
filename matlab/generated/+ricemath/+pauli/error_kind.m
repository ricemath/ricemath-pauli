function varargout = error_kind(value)
% ERROR_KIND Call the C library error_kind function.
% Usage: result = ricemath.pauli.error_kind(value)
% Inputs: real arrays of encoded C status codes.
% Outputs: exact integer counts or codes; input array shape is preserved.
% Two outputs return C errors in err; one output throws ricemath:pauli:<kind>.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_pauli_call('error_kind', value);
end
