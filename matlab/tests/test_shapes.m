function test_shapes()
    % TEST_SHAPES Slice, buffer, exact word and guarded callback contracts.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function rng = ricemath_pauli_test_stream()
%! value = uint64(0);
%! function word = next()
%!     value = bitxor(value, uint64(1));
%!     word = value;
%! end
%! rng = @next;
%!endfunction

%!test
%! % Given one-qubit Rust inputs, when each wrapper runs, then its bits agree.
%! % Expected words/gates checked by one native Rust run (H, X, and identity).
%! t = struct('n', 1, 'bits', uint64([1; 0; 0; 1]), 'signs', uint64(0));
%! p = struct('n', 1, 'x', uint64(1), 'z', uint64(0), 'phase', 0);
%! h = [0; 0; 0];
%! assert(ricemath.pauli.is_symplectic(1, t.bits), 1);
%! a = ricemath.pauli.apply_circuit(t, h);
%! assert(a.bits, uint64([0; 1; 1; 0]));
%! assert(a.signs, uint64(0));
%! q = ricemath.pauli.conjugate_inverse(a, p);
%! assert(q.x, uint64(0)); assert(q.z, uint64(1)); assert(q.phase, 0);
%! assert(ricemath.pauli.invert_circuit(1, [1; 0; 0]), [2; 0; 0]);
%! assert(ricemath.pauli.cancel_inverse_pairs(1, [h; h]), zeros(0, 1));
%! q = ricemath.pauli.propagate_pauli(h, p);
%! assert(q.x, uint64(0)); assert(q.z, uint64(1)); assert(q.phase, 0);
%! q = ricemath.pauli.propagate_pauli_back(h, p);
%! assert(q.x, uint64(0)); assert(q.z, uint64(1)); assert(q.phase, 0);
%! assert(ricemath.pauli.synthesize(a), h);
%! z = ricemath.pauli.pauli_to_z_circuit(p);
%! assert(z.gates, h); assert(z.target, 0);
%! for name = {'random_pauli', 'random_pauli_nonidentity'}
%!     q = feval(['ricemath.pauli.', name{1}], 1, @() uint64(1));
%!     assert(q.x, uint64(1)); assert(q.z, uint64(1)); assert(q.phase, 2);
%! end
%! % A periodic 1,0 stream draws X then Z, with negative X sign.
%! r = ricemath.pauli.random_clifford(1, ricemath_pauli_test_stream());
%! assert(r.bits, t.bits); assert(r.signs, uint64(1));


%!test
%! % Given empty circuits, when forwarded, then Rust permits the empty slice.
%! p = struct('n', 64, 'x', bitshift(uint64(1), 63), 'z', uint64(0), 'phase', 0);
%! q = ricemath.pauli.propagate_pauli([], p);
%! assert(q.x, p.x);
%! assert(ricemath.pauli.invert_circuit(64, []), zeros(0, 1));
%! assert(ricemath.pauli.cancel_inverse_pairs(64, []), zeros(0, 1));
%! try
%!     ricemath.pauli.is_symplectic(1, uint64([1; 0]));
%!     error('test:missing', 'Expected length failure');
%! catch problem
%!     assert(problem.identifier, 'ricemath:pauli:size_mismatch');
%! end

%!test
%! % Given a failing user callback, when C returns, then its identifier survives.
%! for name = {'random_clifford', 'random_pauli', 'random_pauli_nonidentity'}
%!     try
%!         feval(['ricemath.pauli.', name{1}], 1, @() error('test:original', 'kept'));
%!         error('test:missing', 'Expected callback failure');
%!     catch problem
%!         assert(problem.identifier, 'test:original');
%!         assert(problem.message, 'kept');
%!     end
%! end
%! for rng = {@() [1, 2], @() 1i, @() NaN}
%!     try
%!         ricemath.pauli.random_pauli(1, rng{1});
%!         error('test:missing', 'Expected callback shape failure');
%!     catch problem
%!         assert(problem.identifier, 'ricemath:pauli:callback');
%!     end
%! end

%!test
%! % Given the scoped export set, when listed, then unrelated exports stay skipped.
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! expected = {'identity', 'letter', 'set_letter', 'weight', 'support', 'product', ...
%! 'symplectic_inner_product', 'commutes', 'apply_h', 'apply_s', 'apply_s_dag', ...
%! 'apply_x', 'apply_y', 'apply_z', 'apply_cx', 'apply_cz', 'apply_swap', ...
%! 'tableau_identity', 'tableau_row', 'apply_gate', 'conjugate', 'compose', 'inverse', ...
%! 'parse_pauli', 'write_pauli', 'parse_tableau', 'write_tableau', 'apply_sqrt_x', ...
%! 'apply_sqrt_x_dag', 'apply_sqrt_y', 'apply_sqrt_y_dag', 'apply_cy', 'apply_iswap', ...
%! 'apply_iswap_dag', 'apply_sqrt_xx', 'apply_sqrt_xx_dag', 'apply_sqrt_yy', ...
%! 'apply_sqrt_yy_dag', 'apply_sqrt_zz', 'apply_sqrt_zz_dag', 'parse_pauli_sparse', ...
%! 'parse_pauli_reversed', 'write_pauli_sparse', 'write_pauli_reversed'};
%! assert(strsplit(strtrim(names)), expected);
