% EXAMPLE Use sizes, circuits, propagation, synthesis and the two-output error form.
% Copyright (c) 2026 Kevin J. Rice
fprintf('words %.12g\n', ricemath.pauli.words(65));
identity = struct('n', 1, 'bits', uint64([1; 0; 0; 1]), 'signs', uint64(0));
hadamard = [0; 0; 0];
tableau = ricemath.pauli.apply_circuit(identity, hadamard);
fprintf('tableau bits %.12g %.12g %.12g %.12g\n', double(tableau.bits));
pauli = struct('n', 1, 'x', uint64(1), 'z', uint64(0), 'phase', 0);
propagated = ricemath.pauli.propagate_pauli(hadamard, pauli);
fprintf('pauli x %.12g z %.12g phase %.12g\n', ...
        double(propagated.x), double(propagated.z), propagated.phase);
gates = ricemath.pauli.synthesize(tableau);
fprintf('synthesis %.12g gates\n', numel(gates) / 3);
[unused, err] = ricemath.pauli.tableau_bits_len(0);
fprintf('error %.12g %s field %s\n', err.status, err.kind_name, err.field);
