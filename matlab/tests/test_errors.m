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
%!     assert(isfield(err, 'field') && isfield(err, 'reason'));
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
%! [result, err] = ricemath.cgt.nim_inverse([1, 0, 2]);
%! assert(isempty(result));
%! assert(err.field, 'a');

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
%! % Given a short sign buffer, when both forms run, then the C detail survives.
%! x = struct('num', 3, 'exp', 0);
%! [result, err] = ricemath.cgt.sign_expansion(x, 1);
%! assert(isempty(result));
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'out');
%! try
%!     ricemath.cgt.sign_expansion(x, 1);
%!     error('test:missing', 'Expected a C error');
%! catch fault
%!     assert(fault.identifier, ['ricemath:cgt:', err.kind_name]);
%!     assert(fault.message, err.message);
%! end

%!test
%! % Given a bad dyadic exponent, when both forms run, then the core field is preserved.
%! x = struct('num', 1, 'exp', 63);
%! [result, err] = ricemath.cgt.birthday(x);
%! assert(isempty(result));
%! assert(err.status, int32(257));
%! assert(err.field, 'exp');
%! assert(err.kind_name, 'invalid_input');
%! assert(err.message, ['invalid input exp: ', err.reason]);
%! try
%!     ricemath.cgt.birthday(x);
%!     error('test:missing', 'Expected a C error');
%! catch fault
%!     assert(fault.identifier, ['ricemath:cgt:', err.kind_name]);
%!     assert(fault.message, err.message);
%! end
%! % Given a previous failure, when a call succeeds, then it has no stale detail.
%! [result, err] = ricemath.cgt.birthday(struct('num', 1, 'exp', 0));
%! assert(~isempty(result) && isempty(err));
