function varargout = tableau_signs_len(value) % One output throws; two return err.
% TABLEAU_SIGNS_LEN Call the C library tableau_signs_len function.
% Usage: result = ricemath.pauli.tableau_signs_len(value)
% Inputs: real arrays of qubit counts.
% Outputs: exact integer counts or codes; input array shape is preserved.
% Errors: ricemath:pauli:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_pauli_call('tableau_signs_len', value);
end
