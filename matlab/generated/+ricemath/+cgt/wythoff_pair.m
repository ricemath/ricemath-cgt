function result = wythoff_pair(k)
% WYTHOFF_PAIR C library wythoff_pair.
% Usage: result = ricemath.cgt.wythoff_pair(k)
% Inputs: k; exact integers, dimensionless nimbers or token counts.
% Dyadics: struct with num and exp, representing num / 2^exp.
% Outputs: native integer array or struct array with the C field names.
% Errors: ricemath:cgt:<kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_cgt_call('wythoff_pair', k);
end
