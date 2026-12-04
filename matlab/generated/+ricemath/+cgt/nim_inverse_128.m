function result = nim_inverse_128(a_lo, a_hi)
% NIM_INVERSE_128 C library nim_inverse_128.
% Usage: result = ricemath.cgt.nim_inverse_128(a_lo, a_hi)
% Inputs: a_lo; a_hi; exact integers, dimensionless nimbers or token counts.
% Dyadics: struct with num and exp, representing num / 2^exp.
% Outputs: native integer array or struct array with the C field names.
% Errors: ricemath:cgt:<kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_cgt_call('nim_inverse_128', a_lo, a_hi);
end
