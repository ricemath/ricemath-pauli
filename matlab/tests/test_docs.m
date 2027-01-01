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
%! location = make_absolute_filename(which('test_docs'));
%! root = canonicalize_file_name(fileparts(fileparts(fileparts(location))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! example = fullfile(root, 'matlab', 'examples', 'example.m');
%! snippets = regexp(document, '```matlab\n([^`]+)```', 'tokens');
%! assert(~isempty(snippets), 'Missing MATLAB example block');
%! source = regexp(document, '```matlab\n(% EXAMPLE[^`]+)```', 'tokens', 'once');
%! assert(~isempty(source), 'Missing complete example');
%! check_lines(fileread(example), source{1}, 'Example source');
%! block = regexp(document, ...
%!     '<!-- expected output of matlab/examples/example.m -->\s*```text\n([^`]+)```', ...
%!     'tokens', 'once');
%! assert(~isempty(block), 'Missing expected output block');
%! actual = evalc(fileread(example));
%! check_lines(actual, block{1}, 'Example output');
%! changed = regexprep(block{1}, '[^\n]', '?', 'once');
%! caught = false;
%! try
%!     check_lines(actual, changed, 'Example output');
%! catch problem
%!     caught = ~isempty(strfind(problem.message, 'Example output line 1:'));
%! end
%! assert(caught, 'An altered output line must be diagnosed');
%! % Given the export list, when documentation is checked, then every binding has a row.
%! command = sprintf('python3 -I "%s" --list', ...
%!                   fullfile(root, 'tools', 'matlab', 'gen_mex.py'));
%! [status, names] = system(command);
%! assert(status, 0);
%! for name = strsplit(strtrim(names))
%!     assert(~isempty(strfind(document, ['`rm_pauli_', name{1}, '`'])), name{1});
%!     assert(~isempty(strfind(document, ['`ricemath.pauli.', name{1}, '('])), name{1});
%! end

%!test
%! % Given page examples, when each runs, then its complete printed output matches.
%! location = make_absolute_filename(which('test_docs'));
%! root = canonicalize_file_name(fileparts(fileparts(fileparts(location))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! blocks = regexp(document, ...
%!     '```matlab\n([^`]+)```\s*(?:<!--[^>]*-->\s*)?```text\n([^`]+)```', 'tokens');
%! sources = regexp(document, '```matlab\n', 'match');
%! assert(numel(blocks), numel(sources), 'Every example needs captured output');
%! assert(numel(blocks) >= 22, 'Quick starts and all 20 functions need examples');
%! for index = 1:numel(blocks)
%!     actual = evalc(blocks{index}{1});
%!     check_lines(actual, blocks{index}{2}, sprintf('Page example %.12g', index));
%! end

%!test
%! % Given public functions, when reading the page, then each has all user fields.
%! location = make_absolute_filename(which('test_docs'));
%! root = canonicalize_file_name(fileparts(fileparts(fileparts(location))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! names = ricemath_pauli_mex('functions');
%! master = fileread(fullfile(root, 'docs', 'pages', 'functions.md'));
%! labels = {'**In plain words:**', '**Call:**', '**Inputs:**', ...
%!           '| Name | Type and size | Unit | Meaning | Limits |', ...
%!           '**Result:**', '**Errors:**', '**Example:**', '**Method:**'};
%! for index = 1:numel(names)
%!     section = regexp(document, ['### ', names{index}, '\n(.*?)(?=\n##|$)'], ...
%!                      'tokens', 'once');
%!     assert(~isempty(section), ['Missing function section: ', names{index}]);
%!     canonical = regexp(master, ['### ', names{index}, ...
%!         '\n\*\*In plain words:\*\* ([^\n]+)'], 'tokens', 'once');
%!     % tableau_row is a seed method, so the shared root-function page has no section.
%!     % Check its exact description here as well as the required fields below.
%!     if isempty(canonical) && strcmp(names{index}, 'tableau_row')
%!         canonical = {'Gives one row of a tableau.'};
%!     end
%!     % The shared page has no section for the extra gates: their wording differs by language.
%!     if ~isempty(canonical)
%!         assert(~isempty(strfind(section{1}, ['**In plain words:** ', canonical{1}])));
%!     else
%!         known = ['^(tableau_identity|(state_)?apply_|stabilizer_canonical_form|', ...
%!                  'letter|set_letter|(parse|write)_pauli_)'];
%!         assert(~isempty(regexp(names{index}, known, 'once')), ...
%!                ['Missing shared description: ', names{index}]);
%!     end
%!     for label = labels
%!         assert(~isempty(strfind(section{1}, label{1})), [names{index}, ': ', label{1}]);
%!     end
%!     assert(~isempty(strfind(document, ['](#', names{index}, ')'])), ...
%!            ['Missing index link: ', names{index}]);
%! end
%! % Given a new reader, when scanning headings, then the user sections come first.
%! headings = {'## Install', '## Quick start', '## Functions', '## Errors', ...
%!             '## Number types', '## Accuracy', '## Release notes', '## Help', ...
%!             '## Technical notes'};
%! position = 0;
%! for heading = headings
%!     found = strfind(document, [heading{1}, char(10)]);
%!     assert(numel(found), 1);
%!     assert(found > position, ['Out of order: ', heading{1}]);
%!     position = found;
%! end
%! assert(~isempty(regexp(document, '<!-- user-page -->\s*$', 'once')));
%! links = regexp(document, '\]\(([^)]+)\)', 'tokens');
%! for link = links
%!     assert(strncmp(link{1}{1}, 'https://', 8) || strncmp(link{1}{1}, '#', 1));
%! end
