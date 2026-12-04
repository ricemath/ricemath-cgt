function result = ricemath_cgt_call(name, varargin)
    % RICEMATH_CGT_CALL Convert and broadcast real inputs for the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    args = {};
    for item = varargin
        value = item{1};
        if isstruct(value) && isscalar(value) && all(isfield(value, {'num', 'exp'}))
            args = [args, {value.num, value.exp}];
        else
            args{end + 1} = value;
        end
    end
    % Whole calls preserve slice shapes and keep text separate from numeric inputs.
    whole = any(strcmp(name, {'blue_red_string_value', 'green_tree_value', ...
                              'green_graph_value', 'nim_winning_move', ...
                              'misere_nim_is_p_position', ...
                              'moore_nim_is_p_position', 'staircase_nim_winning_move', ...
                              'lasker_nim_is_p_position', 'octal_grundy', 'octal_period', ...
                              'hex_grundy', 'subtraction_grundy', 'subtraction_period', ...
                              'sign_expansion', 'from_sign_expansion'}));
    shape = 0;
    for index = 1:numel(args)
        value = args{index};
        if whole && ischar(value)
            continue
        end
        validate_numeric(value);
        args{index} = double(value);
        if whole
            continue
        end
        try
            shape = bsxfun(@plus, shape, zeros(size(value)));
        catch
            error('ricemath:cgt:invalid_input', 'Input shapes cannot broadcast');
        end
    end
    if whole
        result = ricemath_cgt_mex(name, args{:});
        return
    end
    for index = 1:numel(args)
        args{index} = bsxfun(@plus, args{index}, shape);
    end
    result = ricemath_cgt_mex(name, args{:});
end

function validate_numeric(value)
    % Validate exact numeric values before conversion to double.
    if ~isnumeric(value) || ~isreal(value) || issparse(value) || ...
            any(abs(double(value(:))) > flintmax) || ...
            (isinteger(value) && any(value(:) ~= cast(double(value(:)), class(value))))
        error('ricemath:cgt:invalid_input', 'Expected full real exact numeric inputs');
    end
end
