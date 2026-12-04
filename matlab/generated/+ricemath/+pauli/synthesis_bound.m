function result = synthesis_bound(value)
% SYNTHESIS_BOUND Call the C library synthesis_bound function.
% Usage: result = ricemath.pauli.synthesis_bound(value)
% Inputs: real arrays of qubit counts.
% Outputs: exact integer counts or codes; input array shape is preserved.
% Errors: ricemath:pauli:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_pauli_call('synthesis_bound', double(value));
end
