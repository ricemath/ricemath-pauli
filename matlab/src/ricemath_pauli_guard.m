function [guard, finish] = ricemath_pauli_guard(rng)
    % RICEMATH_PAULI_GUARD Retain callback exceptions until after C has returned.
    % Copyright (c) 2026 Kevin J. Rice
    if ~isa(rng, 'function_handle')
        error('ricemath:pauli:invalid_input', 'rng must be a function handle.');
    end
    saved = [];
    guard = @guard_draw;
    finish = @guard_check;

    function word = guard_draw()
        word = NaN;
        if ~isempty(saved)
            return
        end
        try
            word = rng();
            if ~isnumeric(word) || ~isreal(word) || ~isscalar(word) || issparse(word) || ...
                    (~isa(word, 'uint64') && (~isfinite(word) || word < 0 || ...
                                              double(word) > flintmax || fix(word) ~= word))
                error('ricemath:pauli:callback', 'rng must return one real unsigned integer word.');
            end
            word = uint64(word);
        catch problem
            saved = problem;
            word = NaN;
        end
    end

    function guard_check()
        if ~isempty(saved)
            rethrow(saved);
        end
    end

end
