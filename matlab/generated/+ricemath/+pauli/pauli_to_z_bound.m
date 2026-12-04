function varargout = pauli_to_z_bound(value) % One output throws; two return err.
% PAULI_TO_Z_BOUND Call the C library pauli_to_z_bound function.
% Usage: result = ricemath.pauli.pauli_to_z_bound(value)
% Inputs: real arrays of qubit counts.
% Outputs: exact integer counts or codes; input array shape is preserved.
% Errors: ricemath:pauli:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_pauli_call('pauli_to_z_bound', value);
end
