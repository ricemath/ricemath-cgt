function varargout = simplest_between(has_lo, lo, has_hi, hi)
% SIMPLEST_BETWEEN C library simplest_between.
% Usage: result = ricemath.cgt.simplest_between(has_lo, lo, has_hi, hi)
% Inputs: has_lo; lo; has_hi; hi; exact integers; slices are real vectors, code is text.
% out_len selects the Grundy prefix length; buffers return column vectors.
% octal_period returns a struct with values and period fields.
% Dyadics: struct with num and exp, representing num / 2^exp.
% Outputs: native integer array or struct array with the C field names.
% [result, err] returns C errors as a struct; err is empty on success.
% Integer storage: struct with bits set to an exact uint64 or int64 array.
% Errors: ricemath:cgt:<kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_cgt_call('simplest_between', has_lo, lo, has_hi, hi);
end
