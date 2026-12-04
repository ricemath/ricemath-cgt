function varargout = sign_expansion(x, out_len)
% SIGN_EXPANSION C library sign_expansion.
% Usage: result = ricemath.cgt.sign_expansion(x, out_len)
% Inputs: x; out_len; exact integers; slices are real vectors, code is text.
% out_len selects the Grundy prefix length; buffers return column vectors.
% octal_period returns a struct with values and period fields.
% Dyadics: struct with num and exp, representing num / 2^exp.
% Outputs: native integer array or struct array with the C field names.
% [result, err] returns C errors as a struct; err is empty on success.
% Integer storage: struct with bits set to an exact uint64 or int64 array.
% Errors: ricemath:cgt:<kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    if nargin < 2; out_len = []; end
    [varargout{1:nargout}] = ricemath_cgt_call('sign_expansion', x, out_len);
end
