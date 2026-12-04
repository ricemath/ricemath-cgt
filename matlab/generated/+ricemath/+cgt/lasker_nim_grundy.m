function result = lasker_nim_grundy(n)
% LASKER_NIM_GRUNDY C library lasker_nim_grundy.
% Usage: result = ricemath.cgt.lasker_nim_grundy(n)
% Inputs: n; exact integers, dimensionless nimbers or token counts.
% Dyadics: struct with num and exp, representing num / 2^exp.
% Outputs: native integer array or struct array with the C field names.
% Errors: ricemath:cgt:<kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_cgt_call('lasker_nim_grundy', n);
end
