function result = is_wythoff_p_position(a, b)
% IS_WYTHOFF_P_POSITION C library is_wythoff_p_position.
% Usage: result = ricemath.cgt.is_wythoff_p_position(a, b)
% Inputs: a; b; exact integers, dimensionless nimbers or token counts.
% Dyadics: struct with num and exp, representing num / 2^exp.
% Outputs: native integer array or struct array with the C field names.
% Errors: ricemath:cgt:<kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_cgt_call('is_wythoff_p_position', a, b);
end
