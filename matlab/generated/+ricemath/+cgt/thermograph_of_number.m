function result = thermograph_of_number(x)
% THERMOGRAPH_OF_NUMBER C library thermograph_of_number.
% Usage: result = ricemath.cgt.thermograph_of_number(x)
% Inputs: x; exact integers, dimensionless nimbers or token counts.
% Dyadics: struct with num and exp, representing num / 2^exp.
% Outputs: native integer array or struct array with the C field names.
% Errors: ricemath:cgt:<kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_cgt_call('thermograph_of_number', x);
end
