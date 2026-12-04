% EXAMPLE Five module calls and one two-output error.
% Copyright (c) 2026 Kevin J. Rice
product = ricemath.cgt.nim_product(16, 16);
fprintf('nim_product(16, 16): %.12g\n', double(product));
values = ricemath.cgt.subtraction_grundy([1, 2], 8);
fprintf('subtraction_grundy({1, 2}):');
fprintf(' %.12g', double(values));
fprintf('\n');
result = ricemath.cgt.octal_period('0.77', 400);
fprintf('octal_period(0.77): %.12g %.12g\n', ...
        double(result.period.start), double(result.period.period));
pair = ricemath.cgt.wythoff_pair(10);
fprintf('wythoff_pair(10): %.12g %.12g\n', double(pair.a), double(pair.b));
value = ricemath.cgt.blue_red_string_value([1, 0, 1]);
fprintf('blue_red_string_value({1, 0, 1}): %.12g/2^%.12g\n', ...
        double(value.num), double(value.exp));
three = struct('num', 3, 'exp', 0);
[~, err] = ricemath.cgt.simplest_between(1, three, 1, three);
code = double(err.status);
fprintf('error: code %.12g kind %.12g %s position %.12g (%s)\n', ...
        code, mod(code, 256), err.kind_name, floor(code / 256) - 1, err.field);
