function test_errors()
    % TEST_ERRORS Prove both output forms preserve native error details.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given each fixture error kind, when both forms run, then details and Display agree.
%! calls = {@() ricemath.cgt.nim_inverse(0), ...
%!          @() ricemath.cgt.blue_red_string_value([1, zeros(1, 64)])};
%! kinds = {'invalid_input', 'no_value'};
%! for index = 1:numel(calls)
%!     [result, err] = calls{index}();
%!     assert(isempty(result));
%!     assert(err.kind_name, kinds{index});
%!     assert(double(mod(err.status, 256)), index);
%!     assert(~isfield(err, 'expected') && ~isfield(err, 'found'));
%!     if index == 1
%!         assert(err.field, 'a');
%!         assert(err.reason, 'the nimber 0 has no inverse');
%!         expected = ['invalid input ', err.field, ': ', err.reason];
%!     else
%!         assert(err.field, '');
%!         expected = ['no value: ', err.reason];
%!     end
%!     assert(err.message, expected);
%!     try
%!         result = calls{index}();
%!         error('test:missing', 'Expected a C error');
%!     catch fault
%!         assert(fault.identifier, ['ricemath:cgt:', kinds{index}]);
%!         assert(fault.message, expected);
%!     end
%! end

%!test
%! % Given a successful call, when two outputs are requested, then err is empty.
%! [result, err] = ricemath.cgt.nim_square(2);
%! assert(result, ricemath.cgt.nim_square(2));
%! assert(isempty(err));

%!test
%! % Given an error after a successful element, when called, then no partial result escapes.
%! [result, err] = ricemath.cgt.nim_inverse([1, 0, 2]);
%! [native, detail] = ricemath_cgt_mex('nim_inverse', [1, 0, 2]);
%! assert(isempty(result) && isempty(native));
%! assert(err.status, detail.status);
%! assert(err.status > 255);
%! assert(err.set, uint32(0));
%! assert(err.reason, detail.reason);
%! assert(err.field, detail.field);
%! assert(sort(fieldnames(err)), sort({'status'; 'kind_name'; 'message'; ...
%!                                   'field'; 'reason'; 'set'}));

%!test
%! % Given positioned errors, when both forms run, then the core field survives.
%! calls = {@() ricemath.cgt.sign_expansion(struct('num', 3, 'exp', 0), 1), ...
%!          @() ricemath.cgt.birthday(struct('num', 1, 'exp', 63))};
%! fields = {'out', 'exp'};
%! for index = 1:numel(calls)
%!     [result, err] = calls{index}();
%!     assert(isempty(result));
%!     assert(err.kind_name, 'invalid_input');
%!     assert(err.field, fields{index});
%!     try
%!         calls{index}();
%!         error('test:missing', 'Expected a C error');
%!     catch fault
%!         assert(fault.identifier, ['ricemath:cgt:', err.kind_name]);
%!         assert(fault.message, err.message);
%!     end
%! end
