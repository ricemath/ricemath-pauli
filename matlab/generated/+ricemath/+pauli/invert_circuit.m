function varargout = invert_circuit(n, gates)
% INVERT_CIRCUIT Call the C library invert_circuit function.
% Inputs: n counts qubits; tableau fields n,bits,signs; pauli fields n,x,z,phase.
% Words are uint64 real vectors; gates are flat real (kind,a,b) triples, zero based.
% rng is a zero-argument handle returning a uint64 scalar random word.
% Outputs: structs with uint64 columns; gates are columns; is_symplectic is 0 or 1.
% pauli_to_z_circuit returns fields gates,target (zero based).
% Two outputs return C errors in err; one output throws ricemath:pauli:<kind>.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_pauli_call('invert_circuit', n, gates);
end
