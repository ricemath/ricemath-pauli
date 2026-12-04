function varargout = version()
% VERSION Call the C library version function.
% Usage: result = ricemath.pauli.version()
% Inputs: none.
% Outputs: text; input array shape is preserved.
% Two outputs return C errors in err; one output throws ricemath:pauli:<kind>.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_pauli_call('version');
end
