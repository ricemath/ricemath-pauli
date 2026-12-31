function test_replay()
    % TEST_REPLAY Compare the native result stream through public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_PAULI_RESULTS');
    assert(~isempty(path), 'RICEMATH_PAULI_RESULTS must name the native results file');
    file = fopen(path, 'r');
    assert(file >= 0, 'Cannot open RICEMATH_PAULI_RESULTS');
    cleanup = onCleanup(@() fclose(file));
    lines = textscan(file, '%s', 'Delimiter', '\n', 'Whitespace', '');
    lines = lines{1};
    frewind(file);
    columns = textscan(file, '%s%s%s%s%s%s%s%s', numel(lines) - 1, ...
                       'Delimiter', '\t', 'Whitespace', '');
    clear cleanup;
    names = function_names();
    bound = ricemath_pauli_mex('functions');
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    random = strsplit(strtrim(fileread(fullfile(root, 'tests/data/random_pauli.tsv'))), '\n');
    random = random(~cellfun(@(s) isempty(s) || s(1) == '#', random));
    text_names = text_functions();
    seen = {};
    oversized = {};
    rows = 0;
    replayed = 0;
    differences = 0;
    for line = 1:numel(lines) - 1
        cells = cellfun(@(column) column{line}, columns, 'UniformOutput', false);
        rows = rows + 1;
        name = names{str2double(cells{3}) + 1};
        if strcmp(cells{2}, 'oversized-index')
            assert(cells{7}, '100'); % WASM input limit, not a C status.
            oversized{end + 1} = name;
            continue
        end
        if ~any(strcmp(bound, name)) || any(strcmp(name, text_names))
            continue
        end
        seen{end + 1} = name;
        args = decode(cells{5});
        stream = uint64([]);
        if strcmp(cells{2}, 'native-random')
            parts = strsplit(cells{4}, ':');
            number = str2double(parts{2});
            source = strsplit(random{number + 1}, '\t');
            stream = typecast(decode(source{3}), 'uint64');
        end
        [actual, err] = invoke(name, args, stream);
        code = 0;
        field = '-';
        if ~isempty(err)
            code = err.status;
            field = err.field;
            if isempty(field)
                field = '-';
            end
        end
        replayed = replayed + 1;
        if ~strcmp(encode(actual), cells{6}) || code ~= str2double(cells{7}) || ...
                ~strcmp(field, cells{8})
            differences = differences + 1;
            if differences <= 10
                fprintf('line %d function %s: status %d/%s field %s/%s bits %d\n', ...
                        line, name, code, cells{7}, field, cells{8}, strcmp(encode(actual), ...
                                                                            cells{6}));
            end
        end
    end
    assert(numel(oversized), 17);
    over = unique(intersect(oversized, bound));
    base = {'cancel_inverse_pairs', 'propagate_pauli', 'propagate_pauli_back'};
    assert(all(ismember(base, over)));
    others = setdiff(over, base);
    assert(all(~cellfun('isempty', regexp(others, '^apply_(sqrt_|cy|iswap|cx|cz|swap|h$|s$|s_dag$|x$|y$|z$)', 'once'))));
    assert(lines{end}, sprintf('END %d', rows));
    assert(sort(unique(seen)), sort(setdiff(intersect(names, bound), text_names)));
    fprintf(['MATLAB replay: %d lines, %d replayed, %d excluded ' ...
             '(17 WASM index-limit rows), %d differences\n'], ...
            rows, replayed, rows - replayed, differences);
    assert(differences, 0);
end

function values = decode(text)
    if isempty(text) || strcmp(text, '-')
        values = [];
        return
    end
    assert(mod(numel(text) + 1, 17), 0);
    halves = sscanf(strrep(text, ',', ' '), '%8x%8x', [2, Inf]);
    bits = bitor(bitshift(uint64(halves(1, :)), 32), uint64(halves(2, :)));
    values = typecast(bits, 'double');
end

function text = encode(values)
    if isempty(values)
        text = '';
        return
    end
    chars = [num2hex(values(:)), repmat(',', numel(values), 1)]';
    text = reshape(chars(1:end - 1), 1, []);
end

function [value, rest] = storage(args, tableau)
    n = args(1);
    w = ceil(n / 64);
    if tableau
        count = 4 * n * w;
        signs = ceil(2 * n / 64);
        value = struct('n', n, 'bits', typecast(args(2:1 + count), 'uint64'), ...
                       'signs', typecast(args(2 + count:1 + count + signs), 'uint64'));
        rest = args(2 + count + signs:end);
    else
        value = struct('n', n, 'phase', args(2), 'x', typecast(args(3:2 + w), 'uint64'), ...
                       'z', typecast(args(3 + w:2 + 2 * w), 'uint64'));
        rest = args(3 + 2 * w:end);
    end
end

function inputs = tableau_inputs(name, args)
    [t, rest] = storage(args, true);
    inputs = {t};
    if any(strcmp(name, {'conjugate', 'conjugate_inverse'}))
        inputs{2} = storage(rest, false);
    elseif strcmp(name, 'compose')
        inputs{2} = storage(rest, true);
    elseif strcmp(name, 'apply_circuit')
        inputs{2} = rest(2:end);
    elseif ~isempty(regexp(name, '^apply_(sqrt_|cy|iswap|cx|cz|swap|h$|s$|s_dag$|x$|y$|z$)', 'once'))
        inputs = [inputs, num2cell(rest)];
    end
end

function [out, err] = invoke(name, args, stream)
    draw = 0;
    switch name
        case 'is_symplectic'
            inputs = {args(1), typecast(args(2:end), 'uint64')};
        case {'words', 'tableau_bits_len', 'tableau_signs_len', 'synthesis_bound', ...
              'pauli_to_z_bound'}
            inputs = {args(1)};
        case {'random_clifford', 'random_pauli', 'random_pauli_nonidentity'}
            inputs = {args(1), @Next};
        case {'invert_circuit', 'cancel_inverse_pairs'}
            inputs = {args(1), args(3:end)};
        case {'propagate_pauli', 'propagate_pauli_back'}
            cut = 1 + 3 * args(1);
            p = storage(args(cut + 1:end), false);
            inputs = {args(2:cut), p};
        case 'pauli_to_z_circuit'
            inputs = {storage(args, false)};
        case 'weight'
            inputs = {storage(args, false)};
        case {'product', 'symplectic_inner_product', 'commutes'}
            [first, rest] = storage(args, false);
            inputs = {first, storage(rest, false)};
        otherwise
            inputs = tableau_inputs(name, args);
    end
    [result, err] = feval(['ricemath.pauli.', name], inputs{:});
    out = [];
    if ~isempty(err)
        return
    end
    if isstruct(result)
        if isfield(result, 'bits')
            out = [result.n, typecast(result.bits(:)', 'double'), typecast(result.signs(:)', ...
                                                                           'double')];
        elseif isfield(result, 'phase')
            out = [result.n, result.phase, typecast(result.x(:)', 'double'), ...
                   typecast(result.z(:)', 'double')];
        else
            out = [numel(result.gates) / 3, result.target, result.gates(:)'];
        end
    else
        out = result(:)';
        if any(strcmp(name, {'synthesize', 'cancel_inverse_pairs'}))
            out = [numel(out) / 3, out];
        end
    end

    function word = Next()
        draw = draw + 1;
        if ~isempty(stream)
            word = uint64(0);
            if draw <= numel(stream)
                word = stream(draw);
            end
        else
            word = typecast(double(draw), 'uint64');
            word = multiply(bitxor(word, bitshift(word, -30)), 'bf58476d1ce4e5b9');
            word = multiply(bitxor(word, bitshift(word, -27)), '94d049bb133111eb');
            word = bitxor(word, bitshift(word, -31));
        end
    end

end

function word = multiply(word, hex)
    % Compute multiplication modulo 2^64 with exact 16-bit limbs.
    rhs = typecast(decode(hex), 'uint64');
    out = uint64(0);
    carry = 0;
    for index = 0:3
        total = carry;
        for part = 0:index
            total = total + double(bitand(bitshift(word, -16 * part), uint64(65535))) * ...
                    double(bitand(bitshift(rhs, -16 * (index - part)), uint64(65535)));
        end
        out = bitor(out, bitshift(uint64(mod(total, 65536)), 16 * index));
        carry = floor(total / 65536);
    end
    word = out;
end

%!test
%! % Given native results, when replayed, all bound rows match status, bits and field.
%! test_replay();

%!test
%! % Given an unset results path, replay fails with the variable name.
%! saved = getenv('RICEMATH_PAULI_RESULTS');
%! unwind_protect
%!     setenv('RICEMATH_PAULI_RESULTS', '');
%!     fail('test_replay()', 'RICEMATH_PAULI_RESULTS');
%! unwind_protect_cleanup
%!     setenv('RICEMATH_PAULI_RESULTS', saved);
%! end_unwind_protect

function names = function_names()
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    source = fileread(fullfile(root, 'wasm/src/lib.rs'));
    block = regexp(source, 'FUNCTION_NAMES[^=]*= \[([^\]]+)\]', 'tokens', 'once');
    names = regexp(block{1}, 'c"([^"]+)"', 'tokens');
    names = [names{:}];
    bound = ricemath_pauli_mex('functions');
    % The state functions are listed by the WebAssembly module in a separate table.
    extra = {'error_kind', 'error_kind_name', 'version', 'zero_state', 'state_apply_gate', ...
             'measure_z', 'measure_pauli', 'reset_z', 'expectation', ...
             'stabilizer_canonical_form', 'states_equal'};
    assert(sort(setdiff(bound, names)), sort(extra));
    [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
    assert(status, 0);
    assert(sort(setdiff(names, bound)), sort(strsplit(strtrim(skipped))));
end

function names = text_functions()
    % Text and letter functions are replayed from their own tables by test_state.m.
    names = {'letter', 'set_letter', 'parse_pauli_sparse', 'parse_pauli_reversed', ...
             'parse_pauli', 'write_pauli_sparse', 'write_pauli_reversed', ...
             'parse_tableau', 'write_tableau', 'tableau_identity'};
end
