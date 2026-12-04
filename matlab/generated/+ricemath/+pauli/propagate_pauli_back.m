function varargout = propagate_pauli_back(gates, pauli) % One output throws; two return err.
% PROPAGATE_PAULI_BACK Call the C library propagate_pauli_back function.
% Inputs: n counts qubits; tableau fields n,bits,signs; pauli fields n,x,z,phase.
% Words are uint64 real vectors; gates are flat real (kind,a,b) triples, zero based.
% rng is a zero-argument handle returning a uint64 scalar random word.
% Outputs: structs with uint64 columns; gates are columns; is_symplectic is 0 or 1.
% pauli_to_z_circuit returns fields gates,target (zero based).
% Errors: ricemath:pauli:<kind>; callback exceptions are rethrown unchanged.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_pauli_call('propagate_pauli_back', gates, pauli);
end
