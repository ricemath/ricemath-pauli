function test_part1()
    % TEST_PART1 Check scalar bindings, shape, errors, version and generated coverage.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected double bits from one native Rust run of words(65),
%! % tableau_bits_len(65), and synthesis_bound(65), converted to f64.
%! assert(typecast(ricemath.pauli.words(65), 'uint64'), bitshift(uint64(1073741824), 32));
%! assert(typecast(ricemath.pauli.tableau_bits_len(65), 'uint64'), ...
%!        bitshift(uint64(1082146816), 32));
%! assert(typecast(ricemath.pauli.synthesis_bound(65), 'uint64'), ...
%!        bitshift(uint64(1086657280), 32));

%!test
%! n = reshape([1, 64, 65, 16384], [2, 2]);
%! assert(ricemath.pauli.words(n), [1, 2; 1, 256]);
%! assert(size(ricemath.pauli.words(zeros(0, 3))), [0, 3]);
%! assert(ricemath.pauli.words(uint16(65)), 2);
%! assert(ricemath.pauli.words([0, 16385]), [0, 257]);

%!test
%! for input = {-1, 1.5, NaN, Inf, 1i, sparse(1), 2^64, 'a'}
%!     caught = false;
%!     try
%!         ricemath.pauli.words(input{1});
%!     catch problem
%!         caught = strcmp(problem.identifier, 'ricemath:pauli:invalid_input');
%!     end
%!     assert(caught);
%! end

%!test
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! manifest = fileread(fullfile(root, 'Cargo.toml'));
%! version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.pauli.version(), version{1});
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(names));
%! assert(sort(ricemath_pauli_mex('functions')), sort(names));
%! for index = 1:numel(names)
%!     assert(exist(fullfile(root, 'matlab', 'generated', '+ricemath', '+pauli', ...
%!                           [names{index}, '.m']), 'file'), 2);
%! end
%! assert(ricemath.pauli.error_kind([0, 257, 514]), [0, 1, 2]);
%! assert(ricemath.pauli.error_kind_name(257), 'invalid_input');
%! assert(ricemath.pauli.tableau_signs_len(65), 3);
%! assert(ricemath.pauli.pauli_to_z_bound(65), 195);

%!test
%! caught = false;
%! try
%!     ricemath.pauli.tableau_bits_len(0);
%! catch problem
%!     caught = strcmp(problem.identifier, 'ricemath:pauli:invalid_input');
%!     assert(~isempty(strfind(problem.message, 'n: the number of qubits')));
%! end
%! assert(caught);

%!test
%! assert(ricemath.pauli.error_kind_name([0; 257]), {'ok'; 'invalid_input'});
%! assert(size(ricemath.pauli.words(ones(2, 1, 3))), [2, 1, 3]);
%! for command = {'missing', 'functions'}
%!     caught = false;
%!     try
%!         ricemath_pauli_mex(command{1}, 1);
%!     catch problem
%!         caught = strcmp(problem.identifier, 'ricemath:pauli:invalid_input');
%!     end
%!     assert(caught);
%! end
