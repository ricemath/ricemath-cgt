function test_shapes()
    % TEST_SHAPES Check slice inputs and column buffers against native Rust bits.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given slice wrappers, when called, then these match one native Rust run
%! % of the same functions and inputs (including every scalar/struct field).
%! x = ricemath.cgt.blue_red_string_value([1, 0, 1]);
%! assert(x, struct('num', int64(3), 'exp', uint32(2)));
%! assert(ricemath.cgt.green_tree_value([0; 1]), uint64(2));
%! assert(ricemath.cgt.green_graph_value([0, 1, 1, 2]), uint64(2));
%! move = ricemath.cgt.nim_winning_move([1, 2]);
%! assert(move, struct('found', int32(1), 'heap', uint64(1), 'size', uint64(1)));
%! assert(ricemath.cgt.misere_nim_is_p_position(1), int32(1));
%! assert(ricemath.cgt.moore_nim_is_p_position([1, 1], 1), int32(1));
%! move = ricemath.cgt.staircase_nim_winning_move([0, 2]);
%! assert(move, struct('found', int32(0), 'heap', uint64(0), 'size', uint64(0)));
%! assert(ricemath.cgt.lasker_nim_is_p_position([1, 1]), int32(1));
%! assert(ricemath.cgt.from_sign_expansion([1, -1, 1]), x);
%! assert(ricemath.cgt.sign_expansion(x), int8([1; -1; 1]));

%!test
%! % Given buffers, when requested, then results match the same native Rust run.
%! assert(ricemath.cgt.subtraction_grundy([1, 2], 8), uint32([0; 1; 2; 0; 1; 2; 0; 1]));
%! period = ricemath.cgt.subtraction_period([1, 2]);
%! assert(period, struct('found', int32(1), 'start', uint64(0), 'period', uint64(3)));
%! expected = uint32([0; 1; 0; 1; 0; 1; 0; 1]);
%! assert(ricemath.cgt.octal_grundy('0.3', 8), expected);
%! assert(ricemath.cgt.hex_grundy('0.3', 8), expected);
%! result = ricemath.cgt.octal_period('0.3', 8);
%! assert(result.values, expected);
%! assert(result.period, struct('found', int32(1), 'start', uint64(0), 'period', uint64(2)));

%!test
%! % Given bad lengths/shapes, when called, then the binding returns its identifier.
%! calls = {@() ricemath.cgt.green_graph_value([0, 1, 2]), ...
%!          @() ricemath.cgt.green_tree_value(zeros(1, 257)), ...
%!          @() ricemath.cgt.nim_winning_move(ones(2, 2)), ...
%!          @() ricemath.cgt.subtraction_grundy(1, -1), ...
%!          @() ricemath.cgt.octal_grundy('0.3', [1, 2]), ...
%!          @() ricemath_cgt_mex('nim_winning_move', ones(2, 2))};
%! for call = calls
%!     try
%!         call{1}();
%!         error('test:missing', 'Expected an error');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:cgt:invalid_input');
%!     end
%! end

%!test
%! % Given empty slices and zero buffers, when allowed by Rust, then shapes persist.
%! assert(ricemath.cgt.green_tree_value([]), uint64(0));
%! assert(ricemath.cgt.green_graph_value([]), uint64(0));
%! assert(ricemath.cgt.blue_red_string_value([]), struct('num', int64(0), 'exp', uint32(0)));
%! assert(ricemath.cgt.from_sign_expansion([]), struct('num', int64(0), 'exp', uint32(0)));
%! assert(size(ricemath.cgt.sign_expansion(struct('num', 0, 'exp', 0))), [0, 1]);
%! assert(size(ricemath.cgt.subtraction_grundy(1, 0)), [0, 1]);
%! assert(size(ricemath.cgt.octal_grundy('0.3', 0)), [0, 1]);
%! assert(ricemath.cgt.misere_nim_is_p_position([]), int32(0));
%! assert(ricemath.cgt.lasker_nim_is_p_position([]), int32(1));

%!test
%! % Given invalid values and text, when converted, then the binding rejects them.
%! calls = {@() ricemath.cgt.from_sign_expansion([1, 0]), ...
%!          @() ricemath.cgt.blue_red_string_value([1, 2]), ...
%!          @() ricemath.cgt.moore_nim_is_p_position([1, 2], [1, 2]), ...
%!          @() ricemath.cgt.hex_grundy(['0.3'; '0.3'], 8), ...
%!          @() ricemath.cgt.octal_grundy(['0.3', char(0), '7'], 8), ...
%!          @() ricemath.cgt.subtraction_grundy([], 0), ...
%!          @() ricemath.cgt.sign_expansion(struct('num', [1, 2], 'exp', 0))};
%! for call = calls
%!     try
%!         call{1}();
%!         error('test:missing', 'Expected an error');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:cgt:invalid_input');
%!     end
%! end
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! assert(skipped, '');
%! assert(ricemath.cgt.nim_winning_move([1; 2]), ricemath.cgt.nim_winning_move([1, 2]));
