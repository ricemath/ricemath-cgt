function varargout = nim_product_128(a_lo, a_hi, b_lo, b_hi)
% NIM_PRODUCT_128 C library nim_product_128.
% Usage: result = ricemath.cgt.nim_product_128(a_lo, a_hi, b_lo, b_hi)
% Inputs: a_lo; a_hi; b_lo; b_hi; exact integers; slices are real vectors, code is text.
% out_len selects the Grundy prefix length; buffers return column vectors.
% octal_period returns a struct with values and period fields.
% Dyadics: struct with num and exp, representing num / 2^exp.
% Outputs: native integer array or struct array with the C field names.
% [result, err] returns C errors as a struct; err is empty on success.
% Integer storage: struct with bits set to an exact uint64 or int64 array.
% Errors: ricemath:cgt:<kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_cgt_call('nim_product_128', a_lo, a_hi, b_lo, b_hi);
end
