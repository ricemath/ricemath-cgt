function result = nim_power_128(a_lo, a_hi, e_lo, e_hi)
% NIM_POWER_128 C library nim_power_128.
% Usage: result = ricemath.cgt.nim_power_128(a_lo, a_hi, e_lo, e_hi)
% Inputs: a_lo; a_hi; e_lo; e_hi; exact integers, dimensionless nimbers or token counts.
% Dyadics: struct with num and exp, representing num / 2^exp.
% Outputs: native integer array or struct array with the C field names.
% Errors: ricemath:cgt:<kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_cgt_call('nim_power_128', a_lo, a_hi, e_lo, e_hi);
end
