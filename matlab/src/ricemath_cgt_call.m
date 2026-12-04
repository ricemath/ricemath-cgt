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
    shape = 0;
    for index = 1:numel(args)
        value = args{index};
        if ~isnumeric(value) || ~isreal(value) || issparse(value) || ...
                any(abs(double(value(:))) > flintmax) || ...
                (isinteger(value) && any(value(:) ~= cast(double(value(:)), class(value))))
            error('ricemath:cgt:invalid_input', 'Expected full real exact numeric inputs');
        end
        args{index} = double(value);
        try
            shape = bsxfun(@plus, shape, zeros(size(value)));
        catch
            error('ricemath:cgt:invalid_input', 'Input shapes cannot broadcast');
        end
    end
    for index = 1:numel(args)
        args{index} = bsxfun(@plus, args{index}, shape);
    end
    result = ricemath_cgt_mex(name, args{:});
end
