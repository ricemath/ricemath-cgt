function varargout = nim_power_128(a_lo, a_hi, e_lo, e_hi)
% NIM_POWER_128 C library nim_power_128.
% Usage: result = ricemath.cgt.nim_power_128(a_lo, a_hi, e_lo, e_hi)
% Inputs: a_lo; a_hi; e_lo; e_hi; exact integers; slices are real vectors, code is text.
% out_len selects the Grundy prefix length; buffers return column vectors.
% octal_period returns a struct with values and period fields.
% Dyadics: struct with num and exp, representing num / 2^exp.
% Outputs: native integer array or struct array with the C field names.
% [result, err] returns C errors as a struct; err is empty on success.
% Integer storage: struct with bits set to an exact uint64 or int64 array.
% Errors: ricemath:cgt:<kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_cgt_call('nim_power_128', a_lo, a_hi, e_lo, e_hi);
end
