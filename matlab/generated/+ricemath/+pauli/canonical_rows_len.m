function varargout = canonical_rows_len(value) % One output throws; two return err.
% CANONICAL_ROWS_LEN Call the C library canonical_rows_len function.
% Usage: result = ricemath.pauli.canonical_rows_len(value)
% Inputs: real arrays of qubit counts.
% Outputs: exact integer counts or codes; input array shape is preserved.
% Errors: ricemath:pauli:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_pauli_call('canonical_rows_len', value);
end
