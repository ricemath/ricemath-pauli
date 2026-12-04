function result = ricemath_pauli_call(name, varargin)
    % RICEMATH_PAULI_CALL Dispatch a generated wrapper to the MEX gateway.
    % Inputs are a function name and real double arrays; outputs retain input shape.
    % Errors use ricemath:pauli:<kind name> and include the C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_pauli_mex(name, varargin{:});
end
