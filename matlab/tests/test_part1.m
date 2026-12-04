function test_part1()
    % TEST_PART1 Check native results, broadcasting, errors, and generated names.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected bits come from one native Rust fixture_results run, not typed values.
%! rows = strsplit(strtrim(fileread(getenv('RICEMATH_CGT_RESULTS'))), '\n');
%! for name = {'nim_square', 'nim_sqrt', 'is_wythoff_p_position'}
%!     matched = false;
%!     for row = rows
%!         fields = strsplit(row{1}, '\t');
%!         if strcmp(fields{3}, name{1}) && strcmp(fields{7}, '0') && ...
%!                 ~strcmp(fields{6}, '0000000000000000')
%!             words = strsplit(fields{5}, ',');
%!             args = cellfun(@(s) double(hex2dec(s)), words, 'UniformOutput', false);
%!             value = feval(['ricemath.cgt.' name{1}], args{:});
%!             if isa(value, 'int32'); value = double(value); end
%!             assert(typecast(value, 'uint64'), uint64(hex2dec(fields{6})));
%!             matched = true; break;
%!         end
%!     end
%!     assert(matched);
%! end
%!test
%! a = ricemath.cgt.nim_product([1; 2], [1, 2, 3]);
%! assert(size(a), [2, 3]);
%! assert(a(:, 1), uint64([1; 2]));
%! assert(size(ricemath.cgt.nim_square(zeros(0, 3))), [0, 3]);
%!test
%! try
%!     ricemath.cgt.nim_inverse(0);
%!     error('test:missing', 'Expected an error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:cgt:invalid_input');
%! end
%!test
%! version = regexp(fileread('Cargo.toml'), 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.cgt.version(), version{1});
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! for name = strsplit(strtrim(names))
%!     assert(exist(fullfile('matlab/generated/+ricemath/+cgt', [name{1} '.m']), 'file'), 2);
%! end
%!test
%! pair = ricemath.cgt.wythoff_pair([1; 2]);
%! assert(ricemath.cgt.is_wythoff_p_position(pair(1).a, pair(1).b), int32(1));
%! x = struct('num', [1, -1], 'exp', 1);
%! options = ricemath.cgt.canonical_options(x);
%! assert(isfield(options, {'has_left', 'has_right', 'left', 'right'}));
%! for invalid = {NaN, Inf, -1, 0.5, 2 * flintmax, 1i, sparse(1), uint64(flintmax) + uint64(1)}
%!     fail = false;
%!     try; ricemath.cgt.nim_square(invalid{1}); catch; fail = true; end
%!     assert(fail);
%! end
%!test
%! % Given the gateway commands, when queried, then every computing wrapper is listed.
%! names = ricemath_cgt_mex('functions');
%! assert(iscell(names) && ~isempty(names));
%! for name = names'
%!     assert(exist(fullfile('matlab/generated/+ricemath/+cgt', [name{1} '.m']), 'file'), 2);
%! end
%! % Given mismatched shapes, when broadcast, then the binding reports its identifier.
%! try
%!     ricemath.cgt.nim_product(ones(2, 2), ones(3, 1));
%!     error('test:missing', 'Expected an error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:cgt:invalid_input');
%! end
