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
%!         expected = ['invalid input ', err.field, ': ', err.reason];
%!     else
%!         assert(err.field, '');
%!         expected = ['no value: ', err.reason];
%!     end
%!     assert(err.message, expected);
%!     try
%!         calls{index}();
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
