function varargout = state_work_len(value) % One output throws; two return err.
% STATE_WORK_LEN Call the C library state_work_len function.
% Usage: result = ricemath.pauli.state_work_len(value)
% Inputs: real arrays of qubit counts.
% Outputs: exact integer counts or codes; input array shape is preserved.
% Errors: ricemath:pauli:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_pauli_call('state_work_len', value);
end
