function varargout = version() % One output throws; two return err.
% VERSION Call the C library version function.
% Usage: result = ricemath.pauli.version()
% Inputs: none.
% Outputs: text; input array shape is preserved.
% Errors: ricemath:pauli:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_pauli_call('version');
end
