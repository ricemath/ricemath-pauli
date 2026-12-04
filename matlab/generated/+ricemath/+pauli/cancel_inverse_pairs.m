function varargout = cancel_inverse_pairs(n, gates) % One output throws; two return err.
% CANCEL_INVERSE_PAIRS Call the C library cancel_inverse_pairs function.
% Inputs: n counts qubits; tableau fields n,bits,signs; pauli fields n,x,z,phase.
% Words are uint64 real vectors; gates are flat real (kind,a,b) triples, zero based.
% rng is a zero-argument handle returning a uint64 scalar random word.
% Outputs: structs with uint64 columns; gates are columns; is_symplectic is 0 or 1.
% pauli_to_z_circuit returns fields gates,target (zero based).
% Errors: ricemath:pauli:<kind>; callback exceptions are rethrown unchanged.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_pauli_call('cancel_inverse_pairs', n, gates);
end
