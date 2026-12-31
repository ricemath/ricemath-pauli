function test_language_gaps()
    % TEST_LANGUAGE_GAPS Replay basic gate, support and row APIs through public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the assigned C functions, when bindings are listed, then nine wrappers exist.
%! names = {'apply_h', 'apply_s', 'apply_s_dag', 'apply_x', 'apply_y', 'apply_z', ...
%!          'apply_swap', 'support', 'tableau_row'};
%! assert(all(ismember(names, ricemath_pauli_mex('functions'))));

%!test
%! % Given plain_api.tsv support data, when support runs, then the stored indices match.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! lines = strsplit(fileread(fullfile(root, 'tests/data/plain_api.tsv')), '\n');
%! count = 0;
%! for line = lines
%! cells = strsplit(line{1}, '\t');
%! if isempty(strfind(cells{1}, 'support(p)')), continue; end
%! text = regexp(cells{1}, '"([^"\n]+)"', 'tokens', 'once');
%! expected = regexp(cells{2}, 'Ok\(\[([^]]*)\]\)', 'tokens', 'once');
%! want = sscanf(strrep(expected{1}, ',', ' '), '%d');
%! assert(ricemath.pauli.support(ricemath.pauli.parse_pauli(text{1})), want);
%! count++;
%! end
%! assert(count > 0);

%!test
%! % Given stored tableaux in conjugate_inverse.tsv, when rows are read, then signs and bits match.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! lines = strsplit(fileread(fullfile(root, 'tests/data/conjugate_inverse.tsv')), '\n');
%! seen = {};
%! for line = lines
%! if isempty(line{1}) || line{1}(1) == '#' || strncmp(line{1}, 'function', 8), continue; end
%! cells = strsplit(line{1}, '\t');
%! if any(strcmp(seen, cells{3})), continue; end
%! seen{end + 1} = cells{3};
%! t = ricemath.pauli.parse_tableau(cells{3}); original = t;
%! rows = strsplit(cells{3}, ',');
%! for r = 0:2 * t.n - 1
%! assert(ricemath.pauli.tableau_row(t, r), ricemath.pauli.parse_pauli(rows{r + 1}));
%! end
%! assert(t, original);
%! end
%! assert(numel(seen) > 10);

%!test
%! % Given word boundaries and empty support, when queried, then indices and column shapes hold.
%! for n = [1, 63, 64, 65, 129]
%! p = ricemath.pauli.parse_pauli(['+', repmat('I', 1, n)]);
%! assert(size(ricemath.pauli.support(p)), [0, 1]);
%! for q = unique([0, n - 1])
%! changed = ricemath.pauli.set_letter(p, q, 2);
%! assert(ricemath.pauli.support(changed), q);
%! assert(ricemath.pauli.support(p), zeros(0, 1));
%! end
%! end

%!test
%! % Given invalid indices or storage, when wrappers run, then both error forms report failure.
%! t = ricemath.pauli.tableau_identity(2); original = t;
%! for name = {'apply_h', 'apply_s', 'apply_s_dag', 'apply_x', 'apply_y', 'apply_z'}
%! fn = str2func(['ricemath.pauli.', name{1}]);
%! [out, err] = fn(t, 2);
%! assert(isempty(out)); assert(err.kind_name, 'invalid_input'); assert(err.field, 'q');
%! fail('fn(t, 2)', 'qubit index');
%! end
%! [out, err] = ricemath.pauli.apply_swap(t, 0, 0);
%! assert(isempty(out)); assert(err.kind_name, 'invalid_input');
%! fail('ricemath.pauli.apply_swap(t, 0, 0)', 'differ');
%! [out, err] = ricemath.pauli.tableau_row(t, 4);
%! assert(isempty(out)); assert(err.kind_name, 'invalid_input');
%! fail('ricemath.pauli.tableau_row(t, 4)', 'invalid input r:');
%! p = ricemath.pauli.parse_pauli('+X'); p.x = uint64(2);
%! [out, err] = ricemath.pauli.support(p);
%! assert(isempty(out)); assert(err.kind_name, 'invalid_input');
%! fail('ricemath.pauli.support(p)', 'a bit at or above');
%! assert(t, original);
