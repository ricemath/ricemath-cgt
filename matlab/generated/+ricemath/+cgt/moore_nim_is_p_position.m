function varargout = moore_nim_is_p_position(heaps, k)
% MOORE_NIM_IS_P_POSITION C library moore_nim_is_p_position.
% Usage: result = ricemath.cgt.moore_nim_is_p_position(heaps, k)
% Inputs: heaps; k; exact integers; slices are real vectors, code is text.
% out_len selects the Grundy prefix length; buffers return column vectors.
% octal_period returns a struct with values and period fields.
% Dyadics: struct with num and exp, representing num / 2^exp.
% Outputs: native integer array or struct array with the C field names.
% [result, err] returns C errors as a struct; err is empty on success.
% Integer storage: struct with bits set to an exact uint64 or int64 array.
% Errors: ricemath:cgt:<kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_cgt_call('moore_nim_is_p_position', heaps, k);
end
