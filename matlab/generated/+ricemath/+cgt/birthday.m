function result = birthday(x)
% BIRTHDAY C library birthday.
% Usage: result = ricemath.cgt.birthday(x)
% Inputs: x; exact integers, dimensionless nimbers or token counts.
% Dyadics: struct with num and exp, representing num / 2^exp.
% Outputs: native integer array or struct array with the C field names.
% Errors: ricemath:cgt:<kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_cgt_call('birthday', x);
end
