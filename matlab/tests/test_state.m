function test_state()
    % TEST_STATE Stabilizer state, measurement and extra gate bindings.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function p = pauli_text(text)
%!    % Signed Pauli text such as '+ZY' to a pauli struct (qubit 0 first).
%!    n = numel(text) - 1;
%!    x = uint64(0);
%!    z = uint64(0);
%!    for q = 1:n
%!        c = text(q + 1);
%!        if c == 'X' || c == 'Y'
%!            x = bitor(x, bitshift(uint64(1), q - 1));
%!        end
%!        if c == 'Z' || c == 'Y'
%!            z = bitor(z, bitshift(uint64(1), q - 1));
%!        end
%!    end
%!    p = struct('n', n, 'x', x, 'z', z, 'phase', 2 * (text(1) == '-'));
%!endfunction
%!function t = state_from(n, circuit)
%!    % Build a state from text such as 'H 0;CX 0 1'.
%!    codes = struct('H', 0, 'S', 1, 'SDG', 2, 'X', 3, 'Y', 4, 'Z', 5, ...
                   'CX', 6, 'CZ', 7, 'SWAP', 8);
%!    gates = zeros(0, 1);
%!    if ~strcmp(circuit, '-')
%!        for part = strsplit(circuit, ';')
%!            word = strsplit(part{1}, ' ');
%!            b = 0;
%!            if numel(word) > 2
%!                b = str2double(word{3});
%!            end
%!            gates = [gates; codes.(word{1}); str2double(word{2}); b];
%!        end
%!    end
%!    t = ricemath.pauli.apply_circuit(ricemath.pauli.zero_state(n), gates);
%!endfunction
%!test
%! % Given the rows of tests/data/state_measure.tsv, when replayed, then outcome, randomness
%! % and state agree.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! lines = strsplit(fileread(fullfile(root, 'tests', 'data', 'state_measure.tsv')), "\n");
%! bad = 0; count = 0;
%! for k = 1:numel(lines)
%!     if isempty(lines{k}) || lines{k}(1) == '#', continue; end
%!     f = strsplit(lines{k}, "\t"); n = str2double(f{2}); t = state_from(n, f{3});
%!     bit = str2double(f{5}); want = str2double(f{6}); count++;
%!     group = strsplit(f{9}, ',');
%!     if strcmp(f{1}, 'expect')
%!         bad += ricemath.pauli.expectation(t, pauli_text(f{4})) ~= want; continue;
%!     end
%!     if strcmp(f{1}, 'z')
%!         m = ricemath.pauli.measure_z(t, strfind(f{4}(2:end), 'Z') - 1, bit);
%!     elseif strcmp(f{1}, 'pauli')
%!         m = ricemath.pauli.measure_pauli(t, pauli_text(f{4}), bit);
%!     elseif strcmp(f{1}, 'reset')
%!         m = ricemath.pauli.reset_z(t, str2double(f{4}), bit);
%!     else
%!         m = struct('outcome', want, 'random', str2double(f{7}), 'state', t);
%!     end
%!     ok = m.outcome == want && m.random == str2double(f{7}) && numel(group) == 2^n;
%!     for g = group
%!         ok = ok && ricemath.pauli.expectation(m.state, pauli_text(g{1})) == 1;
%!     end
%!     bad += ~ok;
%! end
%! assert(count > 1000); assert(bad, 0);
%!test
%! % Given a Bell state, when canonical form and equality are called, the form is fixed.
%! a = state_from(2, 'H 0;CX 0 1'); b = state_from(2, 'H 1;CX 1 0');
%! r = ricemath.pauli.stabilizer_canonical_form(a);
%! assert(r.rows, uint64([3; 0; 0; 3])); assert(r.signs, uint64(0));
%! assert(ricemath.pauli.states_equal(a, b), 1);
%! assert(ricemath.pauli.states_equal(a, state_from(2, '-')), 0);
%! g = ricemath.pauli.state_apply_gate(state_from(2, '-'), [0; 0; 0]);
%! assert(g, state_from(2, 'H 0'));
%!test
%! % Given pairs of gates, when applied in turn, then the known identities hold.
%! t = state_from(2, 'H 0;CX 0 1;S 1');
%! f = @ricemath.pauli.apply_sqrt_x;
%! assert(f(f(t, 1), 1), ricemath.pauli.apply_circuit(t, [3; 1; 0]));
%! f = @ricemath.pauli.apply_sqrt_y;
%! assert(f(f(t, 0), 0), ricemath.pauli.apply_circuit(t, [4; 0; 0]));
%! assert(ricemath.pauli.apply_sqrt_y_dag(ricemath.pauli.apply_sqrt_y(t, 0), 0), t);
%! assert(ricemath.pauli.apply_sqrt_x_dag(ricemath.pauli.apply_sqrt_x(t, 1), 1), t);
%! pairs = {'iswap', 'sqrt_xx', 'sqrt_yy', 'sqrt_zz'};
%! for k = 1:numel(pairs)
%!     up = str2func(['ricemath.pauli.apply_', pairs{k}]);
%!     down = str2func(['ricemath.pauli.apply_', pairs{k}, '_dag']);
%!     assert(down(up(t, 0, 1), 0, 1), t);
%! end
%! % CY is S-dagger on the target, CX, then S on the target.
%! cy = ricemath.pauli.apply_cy(t, 0, 1);
%! assert(cy, ricemath.pauli.apply_circuit(t, [2; 1; 0; 6; 0; 1; 1; 1; 0]));
%!test
%! % Given invalid input, when a new function is called, then it raises the error of the package.
%! t = state_from(2, 'H 0;CX 0 1');
%! calls = {@() ricemath.pauli.measure_z(t, 2, 0), @() ricemath.pauli.reset_z(t, 7, 0), ...
%!          @() ricemath.pauli.expectation(t, pauli_text('+Z')), ...
%!          @() ricemath.pauli.measure_pauli(t, pauli_text('+Z'), 0), ...
%!          @() ricemath.pauli.states_equal(t, state_from(3, '-')), ...
%!          @() ricemath.pauli.apply_cy(t, 0, 0), @() ricemath.pauli.apply_sqrt_x(t, 5), ...
%!          @() ricemath.pauli.apply_iswap(t, 0, 4), @() ricemath.pauli.zero_state(0), ...
%!          @() ricemath.pauli.state_apply_gate(t, [0; 9; 0])};
%! for k = 1:numel(calls)
%!     try
%!         calls{k}(); assert(false, 'no error');
%!     catch problem
%!         assert(strncmp(problem.identifier, 'ricemath:pauli:', 15), problem.message);
%!     end
%! end
%!test
%! % Given the C header, when compared with the package, each function is bound or listed.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! header = fileread(fullfile(root, 'capi', 'include', 'ricemath_pauli.h'));
%! names = regexp(header, 'rm_pauli_(\w+)\(', 'tokens'); names = unique([names{:}]);
%! bound = ricemath_pauli_mex('functions');
%! [status, text] = system('python3 -I tools/matlab/gen_mex.py --list-skipped'); assert(status, 0);
%! reasons = struct('state_work_len', 'sized inside', 'canonical_rows_len', 'sized inside', ...
%!     'state_apply_circuit', 'apply_circuit');
%! left = setdiff(setdiff(names, bound), strsplit(strtrim(text)));
%! assert(setdiff(left, fieldnames(reasons)'), cell(1, 0));
%! % A list without one function names it.
%! assert(setdiff({'measure_z', 'weight'}, {'weight'}), {'measure_z'});
