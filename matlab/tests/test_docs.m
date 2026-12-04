function test_docs()
    % TEST_DOCS Keep the documented example and API equal to the binding.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function check_lines(actual, expected, label)
%! actual = strsplit(actual, '\n', 'collapsedelimiters', false);
%! expected = strsplit(expected, '\n', 'collapsedelimiters', false);
%! for index = 1:max(numel(actual), numel(expected))
%!     assert(index <= numel(actual) && index <= numel(expected), ...
%!            '%s line %.12g: missing line', label, index);
%!     assert(strcmp(actual{index}, expected{index}), ...
%!            '%s line %.12g: expected "%s", got "%s"', ...
%!            label, index, expected{index}, actual{index});
%! end
%!endfunction

%!test
%! % Given the document, when the example runs, then source and output match by line.
%! location = make_absolute_filename(mfilename('fullpath'));
%! root = canonicalize_file_name(fileparts(fileparts(fileparts(location))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! example = fullfile(root, 'matlab', 'examples', 'example.m');
%! snippets = regexp(document, '```matlab\n([^`]+)```', 'tokens');
%! assert(~isempty(snippets), 'Missing MATLAB example block');
%! check_lines(fileread(example), snippets{end}{1}, 'Example source');
%! block = regexp(document, ...
%!     '<!-- expected output of matlab/examples/example.m -->\s*```text\n([^`]+)```', ...
%!     'tokens', 'once');
%! assert(~isempty(block), 'Missing expected output block');
%! actual = evalc('run(example)');
%! check_lines(actual, block{1}, 'Example output');
%! changed = regexprep(block{1}, '[^\n]', '?', 'once');
%! caught = false;
%! try
%!     check_lines(actual, changed, 'Example output');
%! catch problem
%!     caught = ~isempty(strfind(problem.message, 'Example output line 1:'));
%! end
%! assert(caught, 'An altered output line must be diagnosed');

%!test
%! % Given the export list, when documentation is checked, then every binding has a row.
%! location = make_absolute_filename(mfilename('fullpath'));
%! root = canonicalize_file_name(fileparts(fileparts(fileparts(location))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! command = sprintf('python3 -I "%s" --list', ...
%!                   fullfile(root, 'tools', 'matlab', 'gen_mex.py'));
%! [status, names] = system(command);
%! assert(status, 0);
%! for name = strsplit(strtrim(names))
%!     assert(~isempty(strfind(document, ['`rm_pauli_', name{1}, '`'])), name{1});
%!     assert(~isempty(strfind(document, ['`ricemath.pauli.', name{1}, '('])), name{1});
%! end
