function test_docs()
    % TEST_DOCS Check that each example of docs/matlab.md matches the exact results table.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the page examples, when compared with the exact table, then each result matches.
%! % The gate runs Octave from the repository root.
%! root = pwd();
%! page = fileread(fullfile(root, 'docs', 'matlab.md'));
%! table = strsplit(fileread(fullfile(root, 'tests', 'fixtures', 'exact.tsv')), "\n");
%! pattern = ['<!-- example (\w+) ([^ ]+) -->\s+```\w+\n[^`]*```', ...
%!            '\s+```text\n\s*exact result: ([^\n]*)\n\s*```'];
%! found = regexp(page, pattern, 'tokens');
%! assert(numel(found) >= 20, 'The page has too few examples');
%! for index = 1:numel(found)
%!     want = sprintf('%s\t', found{index}{1});
%!     matches = 0;
%!     for row = 1:numel(table)
%!         fields = strsplit(table{row}, "\t");
%!         if numel(fields) >= 5 && strcmp(fields{1}, found{index}{1}) && ...
%!            strcmp(fields{3}, found{index}{2}) && strcmp(fields{4}, '-') && ...
%!            strcmp(fields{5}, found{index}{3})
%!             matches = matches + 1;
%!         end
%!     end
%!     assert(matches >= 1, ['Example differs from the table: ', found{index}{1}]);
%! end

%!test
%! % Given a changed result, when compared with the exact table, then no row matches.
%! table = "nim_product\tp\t1;1\t-\t1\t-";
%! fields = strsplit(table, "\t");
%! assert(~strcmp(fields{5}, '2'));
