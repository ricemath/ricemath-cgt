function result = simplest_between(has_lo, lo, has_hi, hi)
% SIMPLEST_BETWEEN C library simplest_between.
% Usage: result = ricemath.cgt.simplest_between(has_lo, lo, has_hi, hi)
% Inputs: has_lo; lo; has_hi; hi; exact integers, dimensionless nimbers or token counts.
% Dyadics: struct with num and exp, representing num / 2^exp.
% Outputs: native integer array or struct array with the C field names.
% Errors: ricemath:cgt:<kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_cgt_call('simplest_between', has_lo, lo, has_hi, hi);
end
