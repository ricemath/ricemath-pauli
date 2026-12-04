function result = error_kind_name(value)
% ERROR_KIND_NAME Call the C library error_kind_name function.
% Usage: result = ricemath.pauli.error_kind_name(value)
% Inputs: real arrays of encoded C status codes.
% Outputs: text; input array shape is preserved.
% Errors: ricemath:pauli:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_pauli_call('error_kind_name', double(value));
end
