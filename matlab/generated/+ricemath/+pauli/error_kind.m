function varargout = error_kind(value) % One output throws; two return err.
% ERROR_KIND Call the C library error_kind function.
% Usage: result = ricemath.pauli.error_kind(value)
% Inputs: real arrays of encoded C status codes.
% Outputs: exact integer counts or codes; input array shape is preserved.
% Errors: ricemath:pauli:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_pauli_call('error_kind', value);
end
