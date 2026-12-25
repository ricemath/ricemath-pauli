function [result, err] = ricemath_pauli_call(name, varargin)
    % RICEMATH_PAULI_CALL Dispatch a generated wrapper to the MEX gateway.
    % Inputs are numeric arrays, storage structs or parse text; outputs follow the C storage model.
    % Errors include C details; callback exceptions retain their original identity.
    % Copyright (c) 2026 Kevin J. Rice
    if strncmp(name, 'random_', 7)
        [varargin{2}, finish] = ricemath_pauli_guard(varargin{2});
        try
            [result, err] = ricemath_pauli_mex(name, varargin{:});
        catch problem
            finish();
            rethrow(problem);
        end
        finish();
    else
        varargin = coerce_inputs(name, varargin);
        [result, err] = ricemath_pauli_mex(name, varargin{:});
    end
    if ~isempty(err)
        err.message = message(err);
        if nargout < 2
            error(['ricemath:pauli:', err.kind_name], '%s', err.message);
        end
    end
end

function text = message(err)
    switch err.kind_name
        case 'invalid_input'
            text = sprintf('invalid input %s: %s', err.field, err.reason);
        case 'size_mismatch'
            text = sprintf('size of %s is %.17g, expected %.17g', ...
                           err.field, err.found, err.expected);
        case 'not_symplectic'
            text = 'the tableau is not symplectic';
        case 'parse'
            text = sprintf('parse error at byte %.17g: %s', err.index, err.reason);
        case 'buffer_too_small'
            text = sprintf('output slice has length %.17g, needs %.17g', err.found, err.expected);
        otherwise
            text = err.reason;
    end
end

function args = coerce_inputs(name, args)
    for index = 1:numel(args)
        if isnumeric(args{index}) || islogical(args{index})
            if ~isa(args{index}, 'uint64') || ~strcmp(name, 'is_symplectic') || index ~= 2
                args{index} = double(args{index});
            end
        elseif ischar(args{index}) && index == 1 && ...
                (strncmp(name, 'parse_pauli_', 12) || strcmp(name, 'parse_tableau'))
            continue
        elseif ~isstruct(args{index})
            error('ricemath:pauli:invalid_input', 'Inputs must be numeric arrays or structs.');
        end
    end
end
