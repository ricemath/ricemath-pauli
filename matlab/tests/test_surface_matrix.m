function test_surface_matrix()
    % TEST_SURFACE_MATRIX Replay all 500 rows of the D5.21 matrix with tolerance 0.
    % Copyright (c) 2026 Kevin J. Rice
    location = make_absolute_filename(mfilename('fullpath'));
    root = fileparts(fileparts(fileparts(location)));
    text = fileread(fullfile(root, 'tools', 'sverif', 'generated', 'surface_matrix.tsv'));
    lines = strsplit(strtrim(text), "\n");
    lines = lines(cellfun(@(s) ~isempty(s) && s(1) ~= '#', lines));
    assert(lines{1}, sprintf('function\tn\ta\tb\to'));
    assert(numel(lines) - 1, 500);
    kinds = struct('H', 0, 'S', 1, 'SDG', 2, 'X', 3, 'Y', 4, 'Z', 5, 'CX', 6, 'CZ', 7, ...
                   'SWAP', 8);
    for index = 2:numel(lines) % row text is the failure context
        cells = strsplit(lines{index}, "\t", 'CollapseDelimiters', false);
        assert(numel(cells), 5);
        n = str2double(cells{2});
        actual = run_row(cells, n, kinds);
        assert(actual, expected_value(cells), 0); % tolerance 0: exact equality
    end
end

function value = expected_value(cells)
    % Expected values come from the matrix; text results are parsed by the package.
    switch cells{1}
        case {'product', 'parse_pauli', 'conjugate'}
            value = ricemath.pauli.parse_pauli(cells{5});
        case {'compose', 'inverse', 'apply_circuit'}
            value = ricemath.pauli.parse_tableau(cells{5});
        case 'commutes'
            value = double(strcmp(cells{5}, 'true'));
            assert(any(strcmp(cells{5}, {'true', 'false'})));
        otherwise
            value = str2double(cells{5});
    end
end

function value = run_row(cells, n, kinds)
    pauli = @(s) ricemath.pauli.parse_pauli(s);
    tableau = @(s) ricemath.pauli.parse_tableau(s);
    switch cells{1}
        case 'product'
            value = ricemath.pauli.product(pauli(cells{3}), pauli(cells{4}));
        case 'commutes'
            value = ricemath.pauli.commutes(pauli(cells{3}), pauli(cells{4}));
        case 'symplectic_inner_product'
            value = ricemath.pauli.symplectic_inner_product(pauli(cells{3}), pauli(cells{4}));
        case 'weight'
            value = ricemath.pauli.weight(pauli(cells{3}));
        case 'parse_pauli'
            value = pauli(cells{3});
        case 'conjugate'
            value = ricemath.pauli.conjugate(tableau(cells{3}), pauli(cells{4}));
        case 'compose'
            value = ricemath.pauli.compose(tableau(cells{3}), tableau(cells{4}));
        case 'inverse'
            value = ricemath.pauli.inverse(tableau(cells{3}));
        case 'apply_circuit'
            gates = [];
            for item = strsplit(cells{3}, ';')
                fields = strsplit(item{1}, ' ');
                gate = [kinds.(fields{1}), str2double(fields{2}), 0];
                if numel(fields) > 2
                    gate(3) = str2double(fields{3});
                end
                gates = [gates; gate(:)]; %#ok<AGROW>
            end
            value = ricemath.pauli.apply_circuit(ricemath.pauli.tableau_identity(n), gates);
        case 'synthesis_bound'
            value = ricemath.pauli.synthesis_bound(n);
        otherwise
            error('test_surface_matrix:row', 'unknown operation %s', cells{1});
    end
    if isstruct(value) && isfield(value, 'phase')
        value = pauli_canonical(value);
    end
end

function value = pauli_canonical(value)
    value = orderfields(value);
end

%!test
%! test_surface_matrix();
