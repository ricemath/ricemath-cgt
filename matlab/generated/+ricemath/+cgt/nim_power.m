function result = nim_power(a, e)
% NIM_POWER C library nim_power.
% Usage: result = ricemath.cgt.nim_power(a, e)
% Inputs: a; e; exact integers, dimensionless nimbers or token counts.
% Dyadics: struct with num and exp, representing num / 2^exp.
% Outputs: native integer array or struct array with the C field names.
% Errors: ricemath:cgt:<kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_cgt_call('nim_power', a, e);
end
