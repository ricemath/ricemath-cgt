function varargout = is_wythoff_p_position(a, b)
% IS_WYTHOFF_P_POSITION C library is_wythoff_p_position.
% Usage: result = ricemath.cgt.is_wythoff_p_position(a, b)
% Inputs: a; b; exact integers; slices are real vectors, code is text.
% out_len selects the Grundy prefix length; buffers return column vectors.
% octal_period returns a struct with values and period fields.
% Dyadics: struct with num and exp, representing num / 2^exp.
% Outputs: native integer array or struct array with the C field names.
% [result, err] returns C errors as a struct; err is empty on success.
% Integer storage: struct with bits set to an exact uint64 or int64 array.
% Errors: ricemath:cgt:<kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_cgt_call('is_wythoff_p_position', a, b);
end
