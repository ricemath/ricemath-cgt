function varargout = wythoff_winning_move(a, b)
% WYTHOFF_WINNING_MOVE C library wythoff_winning_move.
% Usage: result = ricemath.cgt.wythoff_winning_move(a, b)
% Inputs: a; b; exact integers; slices are real vectors, code is text.
% out_len selects the Grundy prefix length; buffers return column vectors.
% octal_period returns a struct with values and period fields.
% Dyadics: struct with num and exp, representing num / 2^exp.
% Outputs: native integer array or struct array with the C field names.
% [result, err] returns C errors as a struct; err is empty on success.
% Integer storage: struct with bits set to an exact uint64 or int64 array.
% Errors: ricemath:cgt:<kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_cgt_call('wythoff_winning_move', a, b);
end
