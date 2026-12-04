function varargout = error_kind_name(value)
% ERROR_KIND_NAME Call the C library error_kind_name function.
% Usage: result = ricemath.pauli.error_kind_name(value)
% Inputs: real arrays of encoded C status codes.
% Outputs: text; input array shape is preserved.
% Two outputs return C errors in err; one output throws ricemath:pauli:<kind>.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_pauli_call('error_kind_name', value);
end
