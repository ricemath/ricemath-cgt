function [result, err] = ricemath_cgt_call(name, varargin)
    % RICEMATH_CGT_CALL Convert and broadcast real inputs for the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    args = expand_inputs(varargin);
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
        if ~isa(value, 'uint64') && ~isa(value, 'int64')
            validate_numeric(value);
            args{index} = double(value);
        end
        if whole
            continue
        end
        try
            shape = bsxfun(@plus, shape, zeros(size(value)));
        catch
            error('ricemath:cgt:invalid_input', 'Input shapes cannot broadcast');
        end
    end
    if ~whole
        for index = 1:numel(args)
            args{index} = bsxfun(@plus, args{index}, zeros(size(shape), class(args{index})));
        end
    end
    [result, err] = ricemath_cgt_mex(name, args{:});
    if ~isempty(err)
        if strcmp(err.kind_name, 'invalid_input')
            err.message = ['invalid input ', err.field, ': ', err.reason];
        else
            err.message = [strrep(err.kind_name, '_', ' '), ': ', err.reason];
        end
        if nargout < 2
            error(['ricemath:cgt:', err.kind_name], '%s', err.message);
        end
    end
end

function args = expand_inputs(inputs)
    % Unpack dyadics and explicit integer storage before broadcasting.
    args = {};
    for item = inputs
        value = item{1};
        if isstruct(value) && isscalar(value) && isfield(value, 'bits')
            % Explicit integer storage avoids double rounding in native ABI replay.
            if ~(isa(value.bits, 'uint64') || isa(value.bits, 'int64')) || ...
                    ~isreal(value.bits) || issparse(value.bits)
                error('ricemath:cgt:invalid_input', 'Expected full real integer storage');
            end
            args{end + 1} = value.bits;
        elseif isstruct(value) && isscalar(value) && all(isfield(value, {'num', 'exp'}))
            args = [args, {value.num, value.exp}];
        else
            if ~ischar(value)
                validate_numeric(value);
            end
            args{end + 1} = value;
        end
    end
end

function validate_numeric(value)
    % Validate exact numeric values before conversion to double.
    if ~isnumeric(value) || ~isreal(value) || issparse(value) || ...
            any(abs(double(value(:))) > flintmax) || ...
            (isinteger(value) && any(value(:) ~= cast(double(value(:)), class(value))))
        error('ricemath:cgt:invalid_input', 'Expected full real exact numeric inputs');
    end
end
