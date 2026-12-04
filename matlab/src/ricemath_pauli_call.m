function result = ricemath_pauli_call(name, varargin)
    % RICEMATH_PAULI_CALL Dispatch a generated wrapper to the MEX gateway.
    % Inputs are numeric arrays or storage structs; outputs follow the C storage model.
    % Errors include C details; callback exceptions retain their original identity.
    % Copyright (c) 2026 Kevin J. Rice
    if strncmp(name, 'random_', 7)
        [varargin{2}, finish] = ricemath_pauli_guard(varargin{2});
        try
            result = ricemath_pauli_mex(name, varargin{:});
        catch problem
            finish();
            rethrow(problem);
        end
        finish();
        return
    end
    for index = 1:numel(varargin)
        if isnumeric(varargin{index}) || islogical(varargin{index})
            if ~isa(varargin{index}, 'uint64') || ~strcmp(name, 'is_symplectic') || index ~= 2
                varargin{index} = double(varargin{index});
            end
        elseif ~isstruct(varargin{index})
            error('ricemath:pauli:invalid_input', 'Inputs must be numeric arrays or structs.');
        end
    end
    result = ricemath_pauli_mex(name, varargin{:});
end
