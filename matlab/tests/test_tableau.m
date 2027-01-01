function test_tableau()
    % TEST_TABLEAU Pauli products, CX/CZ, compose and tableau text against the fixtures.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function rows = fixture_rows(name, first)
%! % Rows of tests/fixtures/<name>.tsv whose first cell is first (all rows when empty).
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! lines = strsplit(fileread(fullfile(root, 'tests', 'fixtures', [name, '.tsv'])), "\n");
%! rows = {};
%! for k = 1:numel(lines)
%! if isempty(lines{k}) || lines{k}(1) == '#' || strncmp(lines{k}, 'function', 8) ...
%!    || strncmp(lines{k}, 'gate', 4), continue; end
%! cells = strsplit(lines{k}, "\t", 'CollapseDelimiters', false);
%! if isempty(first) || strcmp(cells{1}, first), rows{end + 1} = cells; end
%! end
%!endfunction
%!function p = pauli_of(text, n)
%! % Signed Pauli text such as '+iXZ' to a pauli struct, qubit 0 first.
%! sign = regexp(text, '^[+-]i?', 'match', 'once');
%! phase = 2 * (sign(1) == '-') + (numel(sign) == 2);
%! x = zeros(ceil(n / 64), 1, 'uint64'); z = x;
%! for q = 1:n
%! c = text(numel(sign) + q); w = floor((q - 1) / 64) + 1;
%! bit = bitshift(uint64(1), mod(q - 1, 64));
%! if c == 'X' || c == 'Y', x(w) = bitor(x(w), bit); end
%! if c == 'Z' || c == 'Y', z(w) = bitor(z(w), bit); end
%! end
%! p = struct('n', n, 'x', x, 'z', z, 'phase', phase);
%!endfunction
%!function text = text_of(p)
%! % Signed Pauli text of a pauli struct.
%! signs = {'+', '+i', '-', '-i'};
%! text = signs{p.phase + 1};
%! letters = 'IXZY';
%! for q = 1:p.n
%! xb = bitget(p.x(ceil(q / 64)), mod(q - 1, 64) + 1);
%! zb = bitget(p.z(ceil(q / 64)), mod(q - 1, 64) + 1);
%! text(end + 1) = letters(1 + xb + 2 * zb);
%! end
%!endfunction

%!test
%! % Given the rows of paulis.tsv, when weight, commutes, product and the inner product
%! % run, then they match.
%! count = 0;
%! for row = fixture_rows('paulis', '')
%! f = row{1}; n = str2double(f{2});
%! if strcmp(f{5}, 'ERROR') || any(strcmp(f{1}, {'identity'})), continue; end
%! a = pauli_of(f{3}, n);
%! if strcmp(f{1}, 'weight')
%! assert(ricemath.pauli.weight(a), str2double(f{5}));
%! elseif strcmp(f{1}, 'support')
%! expected = sscanf(strrep(f{5}, ',', ' '), '%d');
%! assert(ricemath.pauli.support(a), expected(:));
%! else
%! b = pauli_of(f{4}, n);
%! switch f{1}
%! case 'product', assert(text_of(ricemath.pauli.product(a, b)), f{5});
%! case 'commutes', assert(ricemath.pauli.commutes(a, b) == 1, strcmp(f{5}, 'true'));
%! case 'symplectic_inner_product'
%! assert(ricemath.pauli.symplectic_inner_product(a, b), str2double(f{5}));
%! otherwise, continue;
%! end
%! end
%! count++;
%! end
%! assert(count > 100);

%!test
%! % Given gates.tsv, when every basic gate wrapper runs, then the
%! % text matches.
%! count = 0;
%! for row = fixture_rows('gates', '')
%! f = row{1}; word = strsplit(f{1}, ' ');
%! if ~any(strcmp(word{1}, {'H', 'S', 'SDG', 'X', 'Y', 'Z', 'CX', 'CZ', 'SWAP'}))
%! continue;
%! end
%! t = ricemath.pauli.parse_tableau(f{2});
%! name = lower(word{1});
%! if strcmp(name, 'sdg'), name = 's_dag'; end
%! fn = str2func(['ricemath.pauli.apply_', name]);
%! args = num2cell(cellfun(@str2double, word(2:end)));
%! if strcmp(f{3}, 'ERROR')
%! try
%! [~, err] = fn(t, args{:});
%! assert(~isempty(err));
%! catch problem
%! assert(strcmp(problem.identifier, 'ricemath:pauli:invalid_input'), problem.message);
%! end
%! else
%! out = fn(t, args{:});
%! assert(ricemath.pauli.write_tableau(out), f{3});
%! end
%! count++;
%! end
%! assert(count > 0);

%!test
%! % Given the rows of ops.tsv for compose, when compose runs, then the text matches.
%! count = 0;
%! for row = fixture_rows('ops', 'compose')
%! f = row{1};
%! if strcmp(f{4}, 'ERROR'), continue; end
%! a = ricemath.pauli.parse_tableau(f{2});
%! b = ricemath.pauli.parse_tableau(f{3});
%! out = ricemath.pauli.compose(a, b);
%! assert(ricemath.pauli.write_tableau(out), f{4});
%! count++;
%! end
%! assert(count > 0);

%!test
%! % Given the rows of text.tsv for parse_tableau, when parsed and written, then the text matches.
%! count = 0;
%! for row = fixture_rows('text', 'parse_tableau')
%! f = row{1};
%! if strcmp(f{3}, 'ERROR')
%! try
%! ricemath.pauli.parse_tableau(f{2}); assert(false, 'no error');
%! catch problem
%! assert(strncmp(problem.identifier, 'ricemath:pauli:', 15));
%! end
%! else
%! assert(ricemath.pauli.write_tableau(ricemath.pauli.parse_tableau(f{2})), f{3});
%! end
%! count++;
%! end
%! assert(count > 50);

%!test
%! % Given a size n, when tableau_identity runs, then compose with it leaves a tableau unchanged.
%! t = ricemath.pauli.parse_tableau('+Z,+X');
%! id = ricemath.pauli.tableau_identity(1);
%! assert(ricemath.pauli.write_tableau(id), '+X,+Z');
%! assert(ricemath.pauli.compose(id, t), t);
%! assert(ricemath.pauli.compose(t, id), t);
%! assert(ricemath.pauli.write_tableau(ricemath.pauli.tableau_identity(3)), ...
%!        '+XII,+IXI,+IIX,+ZII,+IZI,+IIZ');

%!test
%! % Given invalid input, when a new function is called, then the error is ricemath:pauli:<kind>.
%! a = pauli_of('+X', 1); b = pauli_of('+XY', 2);
%! t = ricemath.pauli.tableau_identity(1);
%! calls = {@() ricemath.pauli.product(a, b), @() ricemath.pauli.commutes(a, b), ...
%!          @() ricemath.pauli.symplectic_inner_product(a, b), @() ricemath.pauli.weight(5), ...
%!          @() ricemath.pauli.apply_cx(t, 0, 0), @() ricemath.pauli.apply_cz(t, 0, 5), ...
%!          @() ricemath.pauli.compose(t, ricemath.pauli.tableau_identity(2)), ...
%!          @() ricemath.pauli.tableau_identity(0), @() ricemath.pauli.parse_tableau('+X,+Q'), ...
%!          @() ricemath.pauli.parse_tableau(7), @() ricemath.pauli.write_tableau(3)};
%! for k = 1:numel(calls)
%! try
%! calls{k}(); assert(false, 'no error');
%! catch problem
%! assert(strncmp(problem.identifier, 'ricemath:pauli:', 15), problem.identifier);
%! end
%! end
%! [~, err] = ricemath.pauli.apply_cx(t, 0, 0);
%! assert(err.kind_name, 'invalid_input');

%!test
%! % Given a header export without a function in the folder, when checked, then the test names it.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! header = fileread(fullfile(root, 'capi', 'include', 'ricemath_pauli.h'));
%! names = regexp(header, 'rm_pauli_(\w+)\(', 'tokens');
%! names = unique([names{:}]);
%! % Each exception has a reason: another name, a gate triple, or a helper that MATLAB
%! % does not need.
%! exceptions = {'identity', 'apply_gate', 'write_pauli', 'state_work_len', ...
%!               'canonical_rows_len', 'state_apply_circuit'};
%! missing = {};
%! for k = 1:numel(names)
%! file = fullfile(root, 'matlab', 'generated', '+ricemath', '+pauli', [names{k}, '.m']);
%! if ~exist(file, 'file') && ~any(strcmp(names{k}, exceptions)), missing{end + 1} = names{k}; end
%! end
%! assert(isempty(missing), ['not in matlab/: ', strjoin(missing, ', ')]);
