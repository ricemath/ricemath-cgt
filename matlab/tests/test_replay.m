function test_replay()
    % TEST_REPLAY Compare public wrappers with every available native ABI row.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_CGT_RESULTS');
    assert(~isempty(path), 'RICEMATH_CGT_RESULTS must name the native fixture results');
    lines = strsplit(strtrim(fileread(path)), '\n');
    count = sscanf(lines{end}, 'END %d');
    assert(isscalar(count) && count == numel(lines) - 1, 'END count');
    bound = ricemath_cgt_mex('functions');
    seen = {};
    missing = {};
    differences = 0;
    replayed = 0;
    for index = 1:count
        fields = strsplit(lines{index}, '\t');
        assert(numel(fields) == 8 && strcmp(fields{1}, 'R'), 'Invalid R line');
        name = fields{3};
        seen{end + 1} = name;
        if ~any(strcmp(name, bound))
            missing{end + 1} = name;
            continue
        end
        replayed = replayed + 1;
        try
            args = arguments(name, slots(fields{5}));
            [result, err] = feval(['ricemath.cgt.', name], args{:});
            status = 0;
            field = '-';
            actual = uint64([]);
            if isempty(err)
                actual = encode_result(name, result);
            else
                assert(isempty(result), 'Error returned a partial result');
                assert(err.set == 0, 'Unexpected numeric error detail');
                status = double(err.status);
                if ~isempty(err.field)
                    field = err.field;
                end
            end
            expected = slots(fields{6});
            same = status == str2double(fields{7}) && strcmp(field, fields{8}) && ...
                   isequal(actual(:), expected(:));
        catch fault
            same = false;
            if differences < 10
                fprintf('%s\n', fault.message);
            end
        end
        if ~same
            differences = differences + 1;
            if differences <= 10
                fprintf('line %d: %s\n', index, name);
            end
        end
    end
    without_rows = setdiff(bound, seen);
    fprintf('MATLAB replay: %d native rows, %d replayed, %d unbound, %d differences\n', ...
            count, replayed, count - replayed, differences);
    unbound = {'thermograph'};
    assert(isequal(sort(unique(missing)), sort(unbound)), 'Functions without bindings changed');
    assert(isequal(sort(without_rows), cell(0, 1)), ...
           'Bound functions without native rows changed');
    assert(differences == 0, 'Fixture replay differs');
end

function words = slots(text)
    % Parse both halves separately so hexadecimal integers never round.
    words = uint64([]);
    if strcmp(text, '-')
        return
    end
    assert(~isempty(regexp(text, '^[0-9a-f]{16}(,[0-9a-f]{16})*$', 'once')), ...
           'Invalid bit slot');
    tokens = char(strsplit(text, ','));
    words = bitor(bitshift(uint64(hex2dec(tokens(:, 1:8))), 32), ...
                  uint64(hex2dec(tokens(:, 9:16))))';
end

function value = stored(words)
    % Explicit typed storage retains every integer bit through public wrappers.
    value = struct('bits', words);
end

function value = dyadic(words)
    % The first ABI slot is signed integer storage; the exponent is a double.
    value = struct('num', typecast(words(1), 'int64'), ...
                   'exp', typecast(words(2), 'double'));
end

function args = arguments(name, words)
    % Translate the native slot ABI into the public wrapper signatures.
    values = typecast(words, 'double');
    args = num2cell(values);
    switch name
        case {'nim_product', 'nim_square', 'nim_power', 'nim_inverse', 'nim_sqrt', ...
              'nim_trace', 'nim_order', 'wythoff_pair', 'is_wythoff_p_position', ...
              'wythoff_winning_move', 'lasker_nim_grundy', 'nim_product_128', ...
              'nim_square_128', 'nim_power_128', 'nim_inverse_128', ...
              'nim_discrete_log', 'nim_is_primitive'}
            args = cellfun(@stored, num2cell(words), 'UniformOutput', false);
        case {'nim_winning_move', 'misere_nim_is_p_position', ...
              'staircase_nim_winning_move', 'lasker_nim_is_p_position'}
            args = {stored(words)};
        case 'moore_nim_is_p_position'
            args = {stored(words(2:end)), values(1)};
        case {'blue_red_string_value', 'green_tree_value', 'green_graph_value', ...
              'from_sign_expansion', 'subtraction_period'}
            args = {values};
        case {'octal_grundy', 'octal_period', 'hex_grundy'}
            args = {char(values(2:end)), values(1)};
        case 'subtraction_grundy'
            args = {values(2:end), values(1)};
        case {'birthday', 'canonical_options', 'thermograph_of_number'}
            args = {dyadic(words)};
        case 'sign_expansion'
            args = {dyadic(words(1:2)), values(3)};
        case 'simplest_between'
            args = {values(1), dyadic(words(2:3)), values(4), dyadic(words(5:6))};
    end
end

function words = numeric_bits(values)
    % Native ABI counts and flags are double slots, unlike stored integers.
    words = typecast(double(values(:)), 'uint64');
    words = words(:)';
end

function words = dyadic_bits(value)
    % Dyadic numerators use integer storage, including negative numerators.
    words = [typecast(value.num, 'uint64'), numeric_bits(value.exp)];
end

function words = encode_result(name, result)
    % Serialize public results in the producer's documented slot order.
    switch name
        case {'nim_product_128', 'nim_square_128', 'nim_power_128', 'nim_inverse_128'}
            words = [result.lo, result.hi];
        case {'blue_red_string_value', 'from_sign_expansion', 'simplest_between'}
            words = dyadic_bits(result);
        case {'nim_winning_move', 'staircase_nim_winning_move'}
            words = [numeric_bits([double(result.found), double(result.heap)]), result.size];
        case 'wythoff_pair'
            words = [result.a, result.b];
        case 'wythoff_winning_move'
            words = [numeric_bits(result.found), result.a, result.b];
        case 'subtraction_period'
            words = numeric_bits([result.start, result.period]);
        case 'octal_period'
            value = result.period;
            words = numeric_bits([double(value.found), double(value.start), ...
                                  double(value.period), double(result.values(:)')]);
        case 'canonical_options'
            words = [numeric_bits([result.has_left, result.has_right]), ...
                     dyadic_bits(result.left), dyadic_bits(result.right)];
        case 'thermograph_of_number'
            words = [dyadic_bits(result.mast), dyadic_bits(result.temperature), ...
                     numeric_bits([result.left_len, result.right_len])];
            for side = {'left', 'right'}
                wall = result.(side{1});
                for row = 1:double(result.([side{1}, '_len']))
                    words = [words, dyadic_bits(wall{row, 1}), dyadic_bits(wall{row, 2})];
                end
            end
        otherwise
            if isa(result, 'uint64')
                words = result(:)';
            else
                words = numeric_bits(result);
            end
    end
end

%!test
%! % Given the native results, when replayed, then status, bits, and fields agree.
%! test_replay();

%!test
%! % Given an unset path, when replay starts, then the error names the variable.
%! original = getenv('RICEMATH_CGT_RESULTS');
%! unwind_protect
%!     setenv('RICEMATH_CGT_RESULTS', '');
%!     fail('test_replay()', 'RICEMATH_CGT_RESULTS');
%! unwind_protect_cleanup
%!     setenv('RICEMATH_CGT_RESULTS', original);
%! end_unwind_protect
