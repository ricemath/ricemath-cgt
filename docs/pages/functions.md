# ricemath-cgt

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cgt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cgt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cgt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cgt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cgt/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cgt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cgt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cgt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cgt/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cgt/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-cgt/blob/main/blood/README.md)

## In plain words

`ricemath-cgt` gives exact answers for two-player games with no luck, such as taking coins from piles. It tells you who wins, which move to play, and what value a position has.

**What you can do with it:**

- Find the winning move at [nim](https://en.wikipedia.org/wiki/Nim) with [nim_winning_move](#nim_winning_move).
- Test who loses at a variant of nim: [misere_nim_is_p_position](#misere_nim_is_p_position), [moore_nim_is_p_position](#moore_nim_is_p_position), [staircase_nim_winning_move](#staircase_nim_winning_move) and [lasker_nim_is_p_position](#lasker_nim_is_p_position).
- List the [Grundy value](https://en.wikipedia.org/wiki/Sprague%E2%80%93Grundy_theorem) of every <abbr title="A pile of tokens, such as coins or stones">heap</abbr> size of a take-away game with [subtraction_grundy](#subtraction_grundy) or [octal_grundy](#octal_grundy), and find where the values start to repeat with [subtraction_period](#subtraction_period) or [octal_period](#octal_period).
- Multiply, divide and take roots of [nimbers](https://en.wikipedia.org/wiki/Nimber) with [nim_product](#nim_product), [nim_inverse](#nim_inverse) and [nim_sqrt](#nim_sqrt).
- Play [Wythoff's game](https://en.wikipedia.org/wiki/Wythoff%27s_game) well with [wythoff_winning_move](#wythoff_winning_move), or list its losing positions with [wythoff_pair](#wythoff_pair).
- Value a [Hackenbush](https://en.wikipedia.org/wiki/Hackenbush) drawing with [blue_red_string_value](#blue_red_string_value), [green_tree_value](#green_tree_value) or [green_graph_value](#green_graph_value).
- Work with [surreal numbers](https://en.wikipedia.org/wiki/Surreal_number): [birthday](#birthday), [simplest_between](#simplest_between) and [sign_expansion](#sign_expansion).
- Build the <abbr title="A drawing of how the value of a game changes as the cost of moving rises">thermograph</abbr> of a game with [thermograph](#thermograph).

**Who uses it:**

- Game designers and puzzle makers. They check which positions of a take-away game lose, so that the game is fair.
- Students and teachers of [combinatorial game theory](https://en.wikipedia.org/wiki/Combinatorial_game_theory). They check hand calculations with exact results.
- Researchers. They tabulate Grundy values of [octal games](https://en.wikipedia.org/wiki/Octal_game) and look for the repeating pattern.
- Mathematicians who study the [finite field](https://en.wikipedia.org/wiki/Finite_field) of nimbers. They compute nim products, orders and discrete logarithms.

**Main topics:**

- [Combinatorial game theory](https://en.wikipedia.org/wiki/Combinatorial_game_theory): the study of games where two players take turns and nobody uses luck.
- [Nim](https://en.wikipedia.org/wiki/Nim): a game of heaps. A move takes <abbr title="One coin or stone in a heap">tokens</abbr> from one heap. The library also covers its variants (<abbr title="Misère play: the player who takes the last token loses">misère</abbr> nim, Moore's nim, staircase nim and Lasker's nim).
- [Sprague–Grundy theorem](https://en.wikipedia.org/wiki/Sprague%E2%80%93Grundy_theorem): every game of this kind has a Grundy value, and a Grundy value of 0 means the player to move loses.
- [Nimbers](https://en.wikipedia.org/wiki/Nimber): the numbers that serve as Grundy values. They have their own addition ([XOR](https://en.wikipedia.org/wiki/Exclusive_or)) and multiplication.
- [Subtraction games](https://en.wikipedia.org/wiki/Subtraction_game) and [octal games](https://en.wikipedia.org/wiki/Octal_game): take-away games that a short rule code describes.
- [Wythoff's game](https://en.wikipedia.org/wiki/Wythoff%27s_game): a game with two heaps whose losing positions follow the [golden ratio](https://en.wikipedia.org/wiki/Golden_ratio).
- [Hackenbush](https://en.wikipedia.org/wiki/Hackenbush): a game where players cut the edges of a drawing.
- [Surreal numbers](https://en.wikipedia.org/wiki/Surreal_number): numbers that are made from games. The library uses the finite ones, which are [dyadic rationals](https://en.wikipedia.org/wiki/Dyadic_rational).
- [Hot games](https://en.wikipedia.org/wiki/Hot_game) and thermographs: games where moving is good for the player who moves.

**A small example.** Take three piles of 3, 4 and 5 coins. The player who takes the last coin wins. Call `nim_winning_move` with the list `[3, 4, 5]`. The result is `Some((0, 1))`: reduce heap 0 to 1 coin. The heaps are then 1, 4 and 5. Their [XOR](https://en.wikipedia.org/wiki/Exclusive_or) is 0, so the other player is in a losing position.

![Binary table of the heaps 3, 4 and 5 before the move (XOR is 2) and after it (XOR is 0)](../images/nim-xor-sum.svg)

Two more results from the tests of the library: `nim_product(2, 2)` is 3, and for the take-away game with the moves `{1, 2}`, `subtraction_grundy` gives the values 0, 1, 2, 0 for the heap sizes 0 to 3.

## Words to know

A word with a dotted underline has a hover definition. Most terms below link to Wikipedia.

- **Game position:** the state of a game at one moment, for example the piles of coins on the table.
- **Heap:** a pile of tokens (coins or stones). Players take tokens from heaps. See [Nim](https://en.wikipedia.org/wiki/Nim).
- **Token:** one coin or stone in a heap.
- **[Normal play](https://en.wikipedia.org/wiki/Normal_play_convention):** the player who makes the last move wins.
- **Misere play:** the player who makes the last move loses. The page writes it without the accent. See [Nim](https://en.wikipedia.org/wiki/Nim).
- **P-position:** a position where the player who must move loses, if the other player plays well. P means "previous player wins". See [Impartial game](https://en.wikipedia.org/wiki/Impartial_game).
- **[Nim](https://en.wikipedia.org/wiki/Nim):** a game with heaps. A move takes any number of tokens from one heap.
- **Nim sum:** the [XOR](https://en.wikipedia.org/wiki/Exclusive_or) of the heap sizes. XOR is a bit operation: each bit of the result is 1 when exactly one of the two bits is 1. See [bitwise operation](https://en.wikipedia.org/wiki/Bitwise_operation).
- **[Nimber](https://en.wikipedia.org/wiki/Nimber):** a whole number that is used as the value of a game position. Nimbers have their own addition (XOR) and their own multiplication.
- **Nim product:** the product of two nimbers under the nimber rules. It is not the usual product.
- **Nimber field:** the nimbers below 2^64 with nim addition and nim product. They form a [finite field](https://en.wikipedia.org/wiki/Finite_field) of 2^64 elements, so you can add, subtract, multiply and divide.
- **[Grundy value](https://en.wikipedia.org/wiki/Sprague%E2%80%93Grundy_theorem):** the nimber that stands for a position. A position with Grundy value 0 is a P-position.
- **[Mex](https://en.wikipedia.org/wiki/Mex_(mathematics)):** the smallest whole number (0, 1, 2, ...) that is not in a given list.
- **Order of a nimber:** the smallest exponent above 0 that gives 1. See [multiplicative order](https://en.wikipedia.org/wiki/Multiplicative_order).
- **Primitive nimber:** a nimber whose powers give every nonzero nimber. See [primitive element](https://en.wikipedia.org/wiki/Primitive_element_(finite_field)).
- **[Discrete logarithm](https://en.wikipedia.org/wiki/Discrete_logarithm):** the exponent `e` with `base` to the power `e` equal to a given number.
- **[Subtraction game](https://en.wikipedia.org/wiki/Subtraction_game):** a one-heap game where a move removes a number of tokens from a fixed list.
- **[Octal game](https://en.wikipedia.org/wiki/Octal_game):** a game with heaps, where a code of octal digits (digits 0 to 7) says which moves are allowed. See [octal](https://en.wikipedia.org/wiki/Octal) numbers.
- **[Hexadecimal](https://en.wikipedia.org/wiki/Hexadecimal) game:** an octal game with one more kind of move: a heap may split in three. Its code uses the digits 0 to 9 and a to f.
- **[Period](https://en.wikipedia.org/wiki/Periodic_sequence):** the length of a pattern that repeats forever in a list of values. The **preperiod** is the part before the repeat starts.
- **[Wythoff's game](https://en.wikipedia.org/wiki/Wythoff%27s_game):** a game with two heaps. A move takes tokens from one heap, or the same number from both heaps.
- **[Golden ratio](https://en.wikipedia.org/wiki/Golden_ratio):** the number (1 + the square root of 5) / 2, about 1.618. It gives the losing positions of Wythoff's game.
- **[Hackenbush](https://en.wikipedia.org/wiki/Hackenbush):** a game where players cut edges of a drawing and remove everything that is no longer joined to the ground. In *Blue-Red* Hackenbush each edge has a colour. In *Green* Hackenbush all edges are the same and both players may cut any edge.
- **[Bridge](https://en.wikipedia.org/wiki/Bridge_(graph_theory)):** an edge of a drawing whose removal cuts the drawing in two parts.
- **Colon principle:** the rule that gives the value of a branch of a green tree from the values of its parts. See [Hackenbush](https://en.wikipedia.org/wiki/Hackenbush).
- **[Surreal number](https://en.wikipedia.org/wiki/Surreal_number):** a number that is made from the games of two players. This library uses the finite ones, which are fractions with a power of 2 below the fraction line.
- **[Dyadic rational](https://en.wikipedia.org/wiki/Dyadic_rational):** a fraction `m / 2^k`, for example 3/8. The library stores such fractions exactly.
- **Birthday:** the day on which a surreal number is made. The number 0 is made on day 0.
- **Sign expansion:** the path of up (+1) and down (-1) steps that leads from 0 to a surreal number.
- **Left option, right option:** the positions that the Left player and the Right player can move to. A game is written `{left options | right options}`.
- **Thermograph:** a picture of how a game changes when the players must move. It has a left wall and a right wall. See [hot game](https://en.wikipedia.org/wiki/Hot_game).
- **Mast:** the value of a game where the walls are vertical lines. It is the [mean value](https://en.wikipedia.org/wiki/Average) of the game.
- **Temperature:** the point where the left wall and the right wall meet.
- **[Overflow](https://en.wikipedia.org/wiki/Integer_overflow):** a result that is too large for the number type. The library then returns an error and never a wrong number.

## How the parts fit together

- **Nimber arithmetic.** [nim_product](#nim_product) is the base. [nim_square](#nim_square), [nim_power](#nim_power) and [nim_inverse](#nim_inverse) build on it. The `_128` versions do the same for numbers up to 2^128 - 1.
- **Nimber fields.** [nim_sqrt](#nim_sqrt) and [nim_trace](#nim_trace) study the structure of the field. [nim_order](#nim_order), [nim_is_primitive](#nim_is_primitive) and [nim_discrete_log](#nim_discrete_log) ask how many powers a nimber has. Call `nim_order` first, then `nim_discrete_log`.
- **Nim positions.** Use [nim_winning_move](#nim_winning_move) for normal play. Use [misere_nim_is_p_position](#misere_nim_is_p_position), [moore_nim_is_p_position](#moore_nim_is_p_position), [staircase_nim_winning_move](#staircase_nim_winning_move) and the two Lasker functions ([lasker_nim_grundy](#lasker_nim_grundy), [lasker_nim_is_p_position](#lasker_nim_is_p_position)) for the variants.
- **Take-away games.** Call [subtraction_grundy](#subtraction_grundy) or [octal_grundy](#octal_grundy) to fill a table of Grundy values. Then call [subtraction_period](#subtraction_period) or [octal_period](#octal_period) to find the repeat. Use [hex_grundy](#hex_grundy) when a heap may split in three.
- **Wythoff's game.** [wythoff_pair](#wythoff_pair) makes the losing positions. [is_wythoff_p_position](#is_wythoff_p_position) tests one position. [wythoff_winning_move](#wythoff_winning_move) gives a move.
- **Hackenbush.** [blue_red_string_value](#blue_red_string_value) gives a surreal number. [green_tree_value](#green_tree_value) and [green_graph_value](#green_graph_value) give a nimber. Use the tree function when the drawing is a tree, and the graph function when it has loops or cycles.
- **Surreal numbers.** Make a fraction with [Dyadic::new](#dyadicnew) or [Dyadic::from_int](#dyadicfrom_int). Then call [birthday](#birthday) to size a buffer, [sign_expansion](#sign_expansion) to fill it, and [from_sign_expansion](#from_sign_expansion) to go back. [simplest_between](#simplest_between) and [canonical_options](#canonical_options) turn a number into its bounds and back.
- **Thermographs.** [thermograph_of_number](#thermograph_of_number) starts a thermograph from a number. [thermograph](#thermograph) joins the thermographs of the options of a game. Then read the result with [Thermograph.mast](#thermographmast), [Thermograph.temperature](#thermographtemperature), [Thermograph.left_wall](#thermographleft_wall) and [Thermograph.right_wall](#thermographright_wall).

The usual order of calls: build the input (a list of heaps, a code or a `Dyadic`), call one analysis function, then read the answer. Most functions do not depend on each other. Only the surreal and thermograph groups pass a `Dyadic` or a `Thermograph` from one call to the next.

![Binary tree of surreal numbers from day 0 to day 3 with the path 0, 1, 1/2, 3/4 highlighted](../images/surreal-birthday-tree.svg)

The drawing shows the idea behind the surreal functions. Each number has one path from 0. The signs of the path are its sign expansion. The length of the path is its birthday.

## Exact numbers and errors

Every function gives an exact result. Some functions return an `Error`. There are two kinds:

- `InvalidInput`: an input is wrong. The error names the input.
- `NoValue`: the input is valid, but the exact result does not fit the result type.

Each real-number function has several input forms. `name` takes `f64`; `name_f32` takes `f32` and rounds once; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. A ratio result is exact when the function has an exact formula. A 64-bit integer that `f64` cannot hold is an error. For example, `name(1.5)` returns `1.5`, `name_f32(1.5_f32)` returns `1.5`, `name_u(1.5)` returns the measured result `1.5`, and `name_ratio((1, 2))` returns the exact ratio `1/2`. The list is in `docs/number-forms.tsv`.

## Nimber arithmetic

### nim_product

**In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.

**More detail:** The nim product is a second way to multiply whole numbers. It is not the usual product: `nim_product(2, 2)` is 3, and `nim_product(16, 16)` is 24. Together with XOR as the sum, it makes the nimbers below 2^64 a [finite field](https://en.wikipedia.org/wiki/Finite_field). The code splits each number in two halves and uses the rules for the numbers 2^(2^k) (a square of such a number F is 3F/2, and a product of different ones is the ordinary product). The result never leaves the range 0 to 2^64 - 1.

**How it fits:** Use [nim_square](#nim_square) when both factors are equal, [nim_power](#nim_power) for repeated products and [nim_inverse](#nim_inverse) to divide. Nim addition is XOR, so the library has no separate function for it. For numbers above 2^64 - 1 use [nim_product_128](#nim_product_128).

**Inputs:** `a` and `b`: nimbers, whole numbers from 0 to 2^64 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

**Method:** It splits each number in two halves and multiplies the halves with the nimber rules.
**Sources:** Conway (1976), On Numbers and Games (not read: no source text was read for it); Lenstra (1978), Nim multiplication (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### nim_square

**In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.

**More detail:** The nim square of `a` is the nim product of `a` with itself. For example `nim_square(2)` is 3. Squaring respects the nim sum: the square of `a` XOR `b` is the XOR of the two squares. So two different inputs never give the same square, and [nim_sqrt](#nim_sqrt) can undo it. Mathematicians call this map the [Frobenius map](https://en.wikipedia.org/wiki/Frobenius_endomorphism).

**How it fits:** It is the special case of [nim_product](#nim_product) with equal factors. [nim_sqrt](#nim_sqrt) reverses it, and [nim_power](#nim_power) gives higher powers.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

**Method:** It calls the nim product with the same number twice.
**Sources:** Status: complete.

### nim_power

**In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.

**More detail:** `nim_power(a, e)` is the nim product of `e` copies of `a`. An exponent of 0 gives 1, also for `a` equal to 0. The nonzero nimbers below 2^64 form a group of 2^64 - 1 elements, so `nim_power(a, 2^64 - 1)` is 1 for every nonzero `a`. The code uses [exponentiation by squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring), so it needs at most about 64 squarings and 64 products, not `e` steps.

**How it fits:** It builds on [nim_product](#nim_product) and [nim_square](#nim_square). [nim_inverse](#nim_inverse) is the power 2^64 - 2, and [nim_order](#nim_order) finds the smallest exponent that gives 1.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. `e`: the exponent, a whole number from 0 to 2^64 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1, also when `a` is 0.

**It fails when:** it never fails.

**Method:** It squares and multiplies along the bits of the exponent.
**Sources:** Status: complete.

### nim_inverse

**In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.

**More detail:** The inverse of `a` is the nimber `x` with `a` times `x` equal to 1 under the nimber rules. For example `nim_inverse(2)` is 3, because `nim_product(2, 3)` is 1. In a group of 2^64 - 1 elements, `a` to the power 2^64 - 1 is 1, so the inverse is `a` to the power 2^64 - 2. This is the [multiplicative inverse](https://en.wikipedia.org/wiki/Multiplicative_inverse) of the field. Zero has no inverse.

**How it fits:** Check the result with [nim_product](#nim_product). [nim_power](#nim_power) does the work inside, and [nim_inverse_128](#nim_inverse_128) is the version for large nimbers.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the nimber `x` with `a` times `x` equal to 1.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

**Method:** It raises `a` to the power 2^64 - 2.
**Sources:** Conway (1976), On Numbers and Games (not read: no source text was read for it). Status: complete.

## Nimber fields

### nim_sqrt

**In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.

**More detail:** The nim square root of `a` is the one nimber whose nim square is `a`. For example `nim_sqrt(3)` is 2, because `nim_square(2)` is 3. Every nimber has exactly one root, so the function never fails. The code raises `a` to the power 2^63, which takes 63 nim squarings. This is not the ordinary [square root](https://en.wikipedia.org/wiki/Square_root) of a whole number.

**How it fits:** It reverses [nim_square](#nim_square). For other powers use [nim_power](#nim_power).

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nimber whose nim square is `a`.

**It fails when:** it never fails.

**Method:** It raises `a` to the power 2^63, which undoes squaring.
**Sources:** Conway (1976), On Numbers and Games (not read: no source text was read for it). Status: complete.

### nim_trace

**In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.

**More detail:** The [trace](https://en.wikipedia.org/wiki/Field_trace) adds the 64 powers `a`, `a` squared, `a` to the power 4, and so on, using XOR. The sum is always 0 or 1. For example `nim_trace(1)` is 0, because 1 is added 64 times and 64 is even. The trace uses the whole field of 2^64 elements, so it is not the parity (odd or even) of `a`. Squaring does not change the trace.

**How it fits:** Each term of the sum is a repeated [nim_square](#nim_square) of `a`; [nim_power](#nim_power) gives single terms. The trace is a tool to study the field, and other functions do not need it.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** 0 or 1, as a whole number.

**It fails when:** it never fails.

**Method:** It adds (XOR) the 64 powers `a`, `a` squared, `a` to the power 4, and so on.
**Sources:** Status: complete.

### nim_order

**In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.

**More detail:** The [multiplicative order](https://en.wikipedia.org/wiki/Multiplicative_order) of `a` is the smallest exponent above 0 with `a` to the power `e` equal to 1. It always divides 2^64 - 1. For example `nim_order(2)` is 3. The code starts from 2^64 - 1 and removes each [prime factor](https://en.wikipedia.org/wiki/Prime_factor) for as long as the power still gives 1. The result tells you how long the cycle of powers of `a` is.

**How it fits:** Use [nim_power](#nim_power) to check the result. [nim_is_primitive](#nim_is_primitive) asks if the order is the largest possible one, and [nim_discrete_log](#nim_discrete_log) uses the same group structure.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the smallest exponent `e` above 0 with `a` to the power `e` equal to 1.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

**Method:** It starts from 2^64 - 1 and removes each prime factor that is not needed.
**Sources:** Conway (1976), On Numbers and Games (not read: no source text was read for it). Status: complete.

### nim_discrete_log

**In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.

**More detail:** The [discrete logarithm](https://en.wikipedia.org/wiki/Discrete_logarithm) answers: which exponent `e` gives `base` to the power `e` equal to `a`? For example `nim_discrete_log(2, 3)` is 2, because the nim square of 2 is 3. The code uses the [Pohlig–Hellman algorithm](https://en.wikipedia.org/wiki/Pohlig%E2%80%93Hellman_algorithm). It solves the problem in each small prime part of the group order with [baby-step giant-step](https://en.wikipedia.org/wiki/Baby-step_giant-step) tables (at most 2589 pairs). Then it joins the parts with the [Chinese remainder theorem](https://en.wikipedia.org/wiki/Chinese_remainder_theorem) and checks the answer with one power. It returns `NoValue` when `a` is not a power of `base`.

**How it fits:** [nim_power](#nim_power) is the reverse step: it turns the exponent back into `a`. Call [nim_order](#nim_order) to learn the range of exponents, and [nim_is_primitive](#nim_is_primitive) to pick a `base` that reaches every nonzero nimber.

**Inputs:** `base`: a nimber from 1 to 2^64 - 1. `a`: a nimber from 1 to 2^64 - 1. Neither has a unit.

**Result:** the smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`.

**It fails when:** `base` or `a` is 0 (`InvalidInput`), or `a` is not a power of `base` (`NoValue`).

**Method:** It solves the problem in each small prime part of the group order and joins the parts.
**Sources:** Lenstra (1978), Nim multiplication (not read: no source text was read for it). Status: not complete: the method (baby-step giant-step with the Chinese remainder step) has no source that was read; no derivation yet.

### nim_is_primitive

**In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.

**More detail:** A nimber is primitive when its powers give every nonzero nimber below 2^64, each one once. That is the case when its order is 2^64 - 1. In the theory of finite fields this is a [primitive element](https://en.wikipedia.org/wiki/Primitive_element_(finite_field)). The number 0 is never primitive, and `nim_is_primitive(0)` is false.

**How it fits:** It tests the result of [nim_order](#nim_order). A primitive nimber is a good `base` for [nim_discrete_log](#nim_discrete_log), because every nonzero target is then a power of it.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** true or false. The number 0 gives false.

**It fails when:** it never fails.

**Method:** It checks that the order of `a` is 2^64 - 1.
**Sources:** Status: complete.

### nim_product_128

**In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.

**More detail:** This is the nim product for numbers up to 2^128 - 1. The code splits each number in two 64-bit halves. It calls [nim_product](#nim_product) on the halves and adds a correction with the number 2^63. For example `nim_product_128(2^64, 2^64)` is 3 times 2^63, which follows the rule that F times F is 3F/2 for F equal to 2^64.

**How it fits:** It extends [nim_product](#nim_product). Use [nim_square_128](#nim_square_128), [nim_power_128](#nim_power_128) and [nim_inverse_128](#nim_inverse_128) for the other operations on large nimbers.

**Inputs:** `a` and `b`: nimbers from 0 to 2^128 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^128 - 1.

**It fails when:** it never fails.

**Method:** It splits each number in two 64-bit halves and uses the nimber rules on the halves.
**Sources:** method of `nim_product`. Status: not complete: same as `nim_product`, which is not complete.

### nim_square_128

**In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.

**More detail:** The nim square of a large nimber is its nim product with itself. For example `nim_square_128(2)` is 3. The code squares the two 64-bit halves with [nim_square](#nim_square) and adds one correction product.

**How it fits:** It extends [nim_square](#nim_square) to 128 bits. [nim_product_128](#nim_product_128) multiplies two different numbers, and [nim_power_128](#nim_power_128) gives higher powers.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^128 - 1.

**It fails when:** it never fails.

**Method:** It takes the nim product of the number with itself.
**Sources:** method of `nim_square`. Status: complete.

### nim_power_128

**In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.

**More detail:** `nim_power_128(a, e)` is the nim product of `e` copies of `a`. An exponent of 0 gives 1, also for `a` equal to 0. The code uses [exponentiation by squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring), so it needs at most 128 steps. The nonzero nimbers below 2^128 form a group of 2^128 - 1 elements.

**How it fits:** It extends [nim_power](#nim_power) to 128 bits. It uses [nim_square_128](#nim_square_128) and [nim_product_128](#nim_product_128), and [nim_inverse_128](#nim_inverse_128) is a special case.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. `e`: the exponent, from 0 to 2^128 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1.

**It fails when:** it never fails.

**Method:** It squares and multiplies along the bits of the exponent.
**Sources:** method of `nim_power`. Status: complete.

### nim_inverse_128

**In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.

**More detail:** The inverse of a large nimber `a` is the nimber that gives 1 when you multiply it with `a`. The code computes `a` to the power 2^128 - 2, because the group of nonzero nimbers below 2^128 has 2^128 - 1 elements. For example `nim_inverse_128(2)` is 3. Zero has no inverse.

**How it fits:** It extends [nim_inverse](#nim_inverse) to 128 bits. Check the result with [nim_product_128](#nim_product_128).

**Inputs:** `a`: a nimber from 1 to 2^128 - 1. It has no unit.

**Result:** the nimber that gives 1 when you multiply it with `a`.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

**Method:** It raises `a` to the power 2^128 - 2.
**Sources:** method of `nim_inverse`. Status: complete.

## Nim positions

### nim_winning_move

**In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.

**More detail:** [Nim](https://en.wikipedia.org/wiki/Nim) has a complete solution. Take the nim sum (the [XOR](https://en.wikipedia.org/wiki/Exclusive_or)) of all heap sizes. When it is 0, the player to move loses, and the function gives nothing. Otherwise a heap exists that you can reduce to make the sum 0: its new size is its old size XOR the sum. For the heaps `[3, 4, 5]` the sum is 2, and heap 0 becomes 3 XOR 2, which is 1. The result `Some((0, 1))` gives the heap index and the new size, not the tokens to take.

**How it fits:** This is the base of the nim group. [misere_nim_is_p_position](#misere_nim_is_p_position) changes the rule for the last token, [moore_nim_is_p_position](#moore_nim_is_p_position) lets a move touch several heaps, and [staircase_nim_winning_move](#staircase_nim_winning_move) and [lasker_nim_is_p_position](#lasker_nim_is_p_position) change the moves.

**Inputs:** `heaps`: a list of heap sizes in tokens. Each size is from 0 to 2^64 - 1. The list can have any length.

**Result:** the heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take.

**It fails when:** it never fails.

**Method:** It computes the nim sum and finds the first heap that can be reduced to cancel it.
**Sources:** Bouton (1901), Nim, a game with a complete mathematical theory (not read: no source text was read for it); Berlekamp and others (1982), Winning Ways for your Mathematical Plays (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### misere_nim_is_p_position

**In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.

**More detail:** In misère play the player who takes the last token loses. [Bouton](https://en.wikipedia.org/wiki/Charles_L._Bouton)'s rule says that it is the same as normal play, with one exception: when every heap has 0 or 1 tokens, the player to move loses if the number of 1-heaps is odd. For example `[1, 1, 1]` is a losing position: the players take one token each in turn, and the player to move takes the third. The empty list gives false, because the player to move has no token to take and does not lose.

**How it fits:** For normal play use [nim_winning_move](#nim_winning_move). [moore_nim_is_p_position](#moore_nim_is_p_position) is the other test for nim with a changed rule.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses, and false if not. An empty list gives false.

**It fails when:** it never fails.

**Method:** It uses Bouton's rule: when all heaps hold at most 1 token, an odd count of 1-heaps loses; if not, a nim sum of 0 loses.
**Sources:** Bouton (1901), Nim, a game with a complete mathematical theory (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### moore_nim_is_p_position

**In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.

**More detail:** In Moore's nim a move takes tokens from at least 1 and at most `k` heaps. With `k` equal to 1 it is ordinary [nim](https://en.wikipedia.org/wiki/Nim). The position loses when, for every bit place in the binary numbers of the heaps, the count of heaps with a 1 in that place divides by `k + 1`. For example `[1, 1, 1]` with `k` equal to 2 loses: there are three 1-bits, and 3 divides by 3. The number `k` limits the number of heaps in a move, not the number of tokens.

**How it fits:** For `k` equal to 1 the answer is the same as the test of [nim_winning_move](#nim_winning_move) (a zero nim sum). [misere_nim_is_p_position](#misere_nim_is_p_position) covers the last-token-loses rule.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. `k`: how many heaps one move may touch, from 1 to 2^32 - 1.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** `k` is 0. The error is `InvalidInput` for `k`.

**Method:** It counts the 1-bits in each bit place over all heaps and checks that each count divides by `k + 1`.
**Sources:** Moore (1910), A generalization of the game called nim (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### staircase_nim_winning_move

**In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.

**More detail:** In staircase nim the coins sit on steps. A move takes any number of coins from one step to the step below. Coins that reach step 0 are out of play, and the game is like [nim](https://en.wikipedia.org/wiki/Nim) on the odd steps, because the other player can move on any coin that lands on an odd step. So the code takes the nim sum of the counts on the odd steps only. For `[2, 0, 1]` the odd steps hold 2 and 1 coins and the sum is 3. The move `(0, 1)` moves 1 coin from step 1 to the ground, and the result counts the coins moved.

**How it fits:** It works like [nim_winning_move](#nim_winning_move) on the odd steps. [lasker_nim_is_p_position](#lasker_nim_is_p_position) covers another variant of nim.

**Inputs:** `coins`: a list of coin counts, each from 0 to 2^64 - 1. Entry `i` is on step `i + 1`. The list can have any length.

**Result:** the index of the step and the number of coins to move, or nothing when you are in a losing position.

**It fails when:** it never fails.

**Method:** It computes the nim sum of the coin counts on the odd steps and ignores the even steps.
**Sources:** Berlekamp and others (1982), Winning Ways for your Mathematical Plays (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### lasker_nim_grundy

**In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.

**More detail:** In Lasker's nim a move either takes tokens from a heap or splits a heap in two nonempty heaps. The [Grundy value](https://en.wikipedia.org/wiki/Sprague%E2%80%93Grundy_theorem) of one heap follows a pattern with period 4: it is `n` when `n` leaves 1 or 2 after division by 4, `n + 1` when it leaves 3, and `n - 1` when it leaves 0 (for `n` above 0). For example the heap of 3 tokens has the value 4. The value of a whole position is the nim sum of the values of its heaps. For the size 2^64 - 1 the true value is 2^64, which does not fit, so the result is 2^64 - 1.

**How it fits:** [lasker_nim_is_p_position](#lasker_nim_is_p_position) uses these values for a whole position. [nim_winning_move](#nim_winning_move) is the plain nim.

**Inputs:** `n`: the heap size in tokens, from 0 to 2^64 - 1.

**Result:** the Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1.

**It fails when:** it never fails.

**Method:** It uses the size modulo 4: the value is `n` for 1 and 2, `n + 1` for 3, and `n - 1` for 0.
**Sources:** Berlekamp and others (1982), Winning Ways for your Mathematical Plays (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### lasker_nim_is_p_position

**In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.

**More detail:** The player to move loses at Lasker's nim exactly when the nim sum of the Grundy values of the heaps is 0. For example `[5, 5]` loses: equal heaps cancel. The empty list loses too. The test is exact for every heap, also for the size 2^64 - 1, where [lasker_nim_grundy](#lasker_nim_grundy) cannot give the true value.

**How it fits:** It applies [lasker_nim_grundy](#lasker_nim_grundy) to each heap and adds the values with XOR, as [nim_winning_move](#nim_winning_move) does for plain nim.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** it never fails.

**Method:** It checks that the nim sum of the Grundy values of the heaps is 0.
**Sources:** Berlekamp and others (1982), Winning Ways for your Mathematical Plays (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

## Subtraction and octal games

### subtraction_grundy

**In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.

**More detail:** In a [subtraction game](https://en.wikipedia.org/wiki/Subtraction_game) you remove a number of tokens that the list `set` allows. The Grundy value of a heap of `n` tokens is the [mex](https://en.wikipedia.org/wiki/Mex_(mathematics)) of the values of the heaps that one move reaches. For the set `{1, 2}` the values for the heaps of 0, 1, 2 and 3 tokens are 0, 1, 2 and 0. A value of 0 means that the player to move loses. A value is never larger than the number of moves in `set`. Fill `out` with one more place than the largest heap you need.

**How it fits:** [subtraction_period](#subtraction_period) finds the repeat of these values without a table length. [octal_grundy](#octal_grundy) covers games where a heap can also split.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled. Each value is at most the length of `set`.

**It fails when:** `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`InvalidInput` for `set`). It also fails with `NoValue` when a value does not fit.

**Method:** It computes each value as the mex of the values of the heaps that one move reaches.
**Sources:** Status: complete.

### subtraction_period

**In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.

**More detail:** The Grundy values of a subtraction game always repeat after some point. This function finds the start of the repeat (the preperiod) and the length of the repeat (the [period](https://en.wikipedia.org/wiki/Periodic_sequence)). For the set `{1, 2}` the result is `(0, 3)`: the values 0, 1, 2 repeat from the start. The code keeps a window of the last `max(set)` values and stops when a window comes back. It gives up with `NoValue` after 2^24 steps.

**How it fits:** [subtraction_grundy](#subtraction_grundy) gives single values. [octal_period](#octal_period) is the same idea for octal games, and it needs a table that you size yourself.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64.

**Result:** two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes.

**It fails when:** `set` is not valid (`InvalidInput` for `set`). It fails with `NoValue` when the search takes more than 2^24 steps.

**Method:** It follows the sequence in a window of fixed width until a window repeats.
**Sources:** Status: not complete: the cycle search has no named source and no derivation yet.

### octal_grundy

**In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.

**More detail:** An [octal game](https://en.wikipedia.org/wiki/Octal_game) is described by a code `0.d1d2...`. Digit `dj` says what a move may do when it takes `j` tokens from a heap: bit 1 takes the whole heap, bit 2 leaves one heap, and bit 4 leaves two nonempty heaps. Kayles is `0.77`, and Dawson's Kayles is `0.07`. The Grundy value is the [mex](https://en.wikipedia.org/wiki/Mex_(mathematics)) of the values that the allowed moves reach. For `0.3` the values for 0 to 3 tokens are 0, 1, 0, 1. A value of 8192 or more is `NoValue`.

**How it fits:** [octal_period](#octal_period) finds the repeat of these values. [hex_grundy](#hex_grundy) adds three-way splits, and [subtraction_grundy](#subtraction_grundy) is the simpler case of removing tokens only.

**Inputs:** `code`: text that starts with `0.`, then 1 to 32 digits from 0 to 7. The last digit is not 0. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled.

**It fails when:** the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`InvalidInput` for `code`). It fails with `NoValue` when a value reaches 8192.

**Method:** It computes each value as the mex of the values of the positions that the code allows.
**Sources:** Guy and others (1956), The G-values of various games (not read: no source text was read for it); Berlekamp and others (1982), Winning Ways for your Mathematical Plays (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### octal_period

**In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.

**More detail:** This function fills `out` as [octal_grundy](#octal_grundy) does. Then it looks for the smallest repeat that the octal periodicity theorem proves. The proof needs `2 * start + period + t` places in `out`, where `t` is the number of digits of the code. For Kayles (`0.77`) with 200 places the result is `Some((71, 12))`: from heap size 71 on, the values repeat every 12 sizes. A result of nothing means that the table is too short to prove a repeat. It does not mean that no repeat exists.

**How it fits:** Use a longer `out` when you get nothing. [octal_grundy](#octal_grundy) gives the values without a search, and [subtraction_period](#subtraction_period) does not need a table length.

**Inputs:** `code`: the same text as for `octal_grundy`. `out`: a list to fill. A longer list gives more proof.

**Result:** the start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).

**Method:** It fills the list and looks for the smallest repeat that the octal periodicity theorem proves.
**Sources:** Guy and others (1956), The G-values of various games (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### hex_grundy

**In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.

**More detail:** A hexadecimal game extends the octal codes with two more kinds of move. The digit bit 8 lets a move leave three nonempty heaps. The first digit `d0` lets a heap split without taking tokens: `4` allows a split in two, `8` a split in three, and `c` both. For `4.0` the values for 0, 1 and 2 tokens are 0, 0 and 1. The Grundy value is the [mex](https://en.wikipedia.org/wiki/Mex_(mathematics)) of the values that the allowed moves reach, and a value of 8192 or more is `NoValue`. The work grows with the cube of the table length.

**How it fits:** It extends [octal_grundy](#octal_grundy). [octal_period](#octal_period) finds the repeat for octal codes only.

**Inputs:** `code`: text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c`. Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. `out`: a list to fill. It can be empty.

**Result:** nothing, but `out` is filled.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).

**Method:** It computes each value as the mex of the values of the positions that the code allows.
**Sources:** Berlekamp and others (1982), Winning Ways for your Mathematical Plays (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

## Surreal numbers

### birthday

**In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.

**More detail:** [Surreal numbers](https://en.wikipedia.org/wiki/Surreal_number) are made in days. On day 0 only 0 exists, and each later day makes new numbers from the old ones. An integer `n` has the birthday `|n|`. Another number `m / 2^k` has the birthday floor of `|x|`, plus 1, plus `k` ([floor](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions) means rounding down). For example 3/4 has the birthday 3. The result counts days, not size, and a number has the same birthday as its opposite.

**How it fits:** The birthday is the length of the [sign_expansion](#sign_expansion), so use it to size that list. [simplest_between](#simplest_between) picks the number with the smallest birthday in a range.

**Inputs:** `x`: a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62.

**Result:** the birthday, a whole number of days. Zero has birthday 0.

**It fails when:** it never fails.

**Method:** An integer has its absolute value as birthday; any other number has the floor of its absolute value, plus 1, plus `k`.
**Sources:** Conway (1976), On Numbers and Games (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### simplest_between

**In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.

**More detail:** The simplest number between two bounds is the one with the smallest birthday. It is the first number that the construction of the surreal numbers makes inside the open range. For example the simplest number between 5/16 and 1/2 is 3/8. The bounds themselves do not count. A bound of nothing means no limit on that side, and two missing bounds give 0. The code tries the integers, and then the halves, quarters and so on.

**How it fits:** [birthday](#birthday) measures how simple a number is. [canonical_options](#canonical_options) goes the other way: it gives bounds for a number, and this function gives the number back.

**Inputs:** `lo` and `hi`: dyadic rationals, or nothing for no bound. If both exist, `lo` is below `hi`.

**Result:** the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0.

**It fails when:** both bounds exist and `lo` is not below `hi` (`InvalidInput` for `hi`). It fails with `NoValue` when the answer does not fit a dyadic rational.

**Method:** It searches the integers and then the halves, quarters and so on, until a number lies in the range.
**Sources:** Conway (1976), On Numbers and Games (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### sign_expansion

**In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.

**More detail:** Every finite surreal number has one path from 0 in the tree of the surreal numbers. Each step goes up (+1) or down (-1). The list of steps is the sign expansion. For 3/4 the signs are +1, -1, +1, and the function returns the count 3. Its length is the birthday. The picture in [How the parts fit together](#how-the-parts-fit-together) shows this path.

**How it fits:** Call [birthday](#birthday) first to size `out`. [from_sign_expansion](#from_sign_expansion) reverses this function.

**Inputs:** `x`: a dyadic rational. `out`: a list of signs to fill. It needs at least `birthday(x)` places.

**Result:** the count of signs written. The signs are +1 or -1.

**It fails when:** `out` is too short (`InvalidInput` for `out`). Nothing is written then.

**Method:** It walks from 0 to `x` in the tree of surreal numbers and records each step.
**Sources:** Conway (1976), On Numbers and Games (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### from_sign_expansion

**In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.

**More detail:** This function follows a list of +1 and -1 signs from 0 in the tree of the surreal numbers and returns the number at the end. For example `[1, -1, 1]` gives 3/4. An empty list gives 0. A list can be valid and still give a number that does not fit a dyadic rational, and then the result is `NoValue`.

**How it fits:** It reverses [sign_expansion](#sign_expansion). The number of signs of the path is the [birthday](#birthday) of the result.

**Inputs:** `signs`: a list of +1 and -1 values. It can have any length. An empty list means 0.

**Result:** the dyadic rational at the end of the path.

**It fails when:** an entry is not +1 or -1 (`InvalidInput` for `signs`). It fails with `NoValue` when the result does not fit a dyadic rational.

**Method:** It walks from 0 in the tree of surreal numbers and follows each sign.
**Sources:** Conway (1976), On Numbers and Games (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### canonical_options

**In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.

**More detail:** A surreal number is written `{left option | right option}`. The canonical form uses the two nearest numbers that are born earlier. For `m / 2^k` with `k` at least 1, they are `x` minus `1 / 2^k` and `x` plus `1 / 2^k`. For example 3/4 is `{1/2 | 1}`. A whole number above 0 has only the left option `n - 1`, and one below 0 has only the right option `n + 1`. Zero has none, and a missing option means an empty side.

**How it fits:** [simplest_between](#simplest_between) finds the number again from these two bounds. [thermograph_of_number](#thermograph_of_number) uses numbers like these as the base of a thermograph.

**Inputs:** `x`: a dyadic rational.

**Result:** a pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero.

**It fails when:** it never fails.

**Method:** For `m / 2^k` with `k` at least 1, the options are `x` minus `1 / 2^k` and `x` plus `1 / 2^k`.
**Sources:** Conway (1976), On Numbers and Games (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

## Hackenbush

### blue_red_string_value

**In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.

**More detail:** In Blue-Red [Hackenbush](https://en.wikipedia.org/wiki/Hackenbush) a stalk is a column of edges on the ground. Left may cut blue edges, and Right may cut red edges. Blue edges are good for Left, and red edges are good for Right. Berlekamp's rule gives the value: the first run of one colour counts as whole numbers (positive for blue, negative for red), and every later edge adds or subtracts half as much as the one before. For example one blue edge with a red edge above it is worth 1/2. The value is a [dyadic rational](https://en.wikipedia.org/wiki/Dyadic_rational), a surreal number.

**How it fits:** For green edges use [green_tree_value](#green_tree_value). The value is a number that [birthday](#birthday) and [sign_expansion](#sign_expansion) can describe.

**Inputs:** `blue`: a list of true or false values, from the ground up. True is a blue edge. False is a red edge. The list can be empty.

**Result:** the exact value, a dyadic rational. An empty list gives 0.

**It fails when:** the value does not fit a dyadic rational (`NoValue`).

**Method:** It uses Berlekamp's rule: the first run of one colour counts whole, and each later edge counts half as much as the one before.
**Sources:** Berlekamp and others (1982), Winning Ways for your Mathematical Plays (not read: no source text was read for it); Siegel (2013), Combinatorial Game Theory (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### green_tree_value

**In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.

**More detail:** In Green Hackenbush both players may cut any edge, so every position has a nimber as its value. The [colon principle](https://en.wikipedia.org/wiki/Hackenbush) gives that value for a tree: the value of a vertex is the nim sum of the values of its children, each plus 1. A tree that is a stalk of three edges has the value 3, as `green_tree_value(&[0, 1, 2])` shows. The list `parent` says which vertex each edge hangs from. A parent must have a lower number than its child, which makes the drawing a tree.

**How it fits:** If the drawing has loops or cycles, use [green_graph_value](#green_graph_value). [blue_red_string_value](#blue_red_string_value) is the coloured version.

**Inputs:** `parent`: a list with one entry for each edge. Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges.

**Result:** the nimber of the tree. An empty list gives 0.

**It fails when:** a parent index is not below its vertex, or there are more than 256 edges (`InvalidInput` for `parent`). It fails with `NoValue` when a value does not fit.

**Method:** It uses the colon principle: the value of a vertex is the nim sum of the values of its children, each plus 1.
**Sources:** Berlekamp and others (1982), Winning Ways for your Mathematical Plays (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### green_graph_value

**In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.

**More detail:** A green drawing may have loops, cycles and edges that float free of the ground. The code finds the [bridges](https://en.wikipedia.org/wiki/Bridge_(graph_theory)), fuses the parts that have no bridge between them, and then uses the colon principle. The number of loops, taken modulo 2, goes into the value. A cycle of three edges on the ground has the value 1, as `green_graph_value(&[(0, 1), (1, 2), (2, 0)])` shows. Parts that do not touch the ground add nothing. The order of the edges does not matter.

**How it fits:** For a drawing that is a tree, [green_tree_value](#green_tree_value) is simpler. The result is a nimber, so you can combine it with other nimbers by XOR.

**Inputs:** `edges`: a list of pairs of vertex labels, from 0 to 256. Label 0 is the ground. There are at most 256 edges.

**Result:** the nimber of the drawing. An empty list gives 0.

**It fails when:** there are more than 256 edges or a label is above 256 (`InvalidInput` for `edges`). It fails with `NoValue` on overflow.

**Method:** It finds the bridges of the drawing, fuses the other parts, and uses the colon principle.
**Sources:** Berlekamp and others (1982), Winning Ways for your Mathematical Plays (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

## Wythoff's game

### wythoff_pair

**In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.

**More detail:** In [Wythoff's game](https://en.wikipedia.org/wiki/Wythoff%27s_game) the losing positions come in pairs. The pair with the index `k` is `(a, b)` with `a` equal to `k` times the [golden ratio](https://en.wikipedia.org/wiki/Golden_ratio), rounded down, and `b` equal to `a + k`. The first pairs are (0, 0), (1, 2), (3, 5), (4, 7) and (6, 10). The code uses exact integer arithmetic and never floating point. The result fails with `NoValue` only when `b` is larger than 2^64 - 1.

**How it fits:** [is_wythoff_p_position](#is_wythoff_p_position) tests a position that you already have. [wythoff_winning_move](#wythoff_winning_move) finds a move to one of these pairs.

![Grid of the losing positions of Wythoff's game for heaps up to 13, with the pairs (1, 2), (3, 5), (4, 7), (6, 10) and (8, 13) and their mirror images](../images/wythoff-losing-positions.svg)

**Inputs:** `k`: the index of the pair, from 0 to 2^64 - 1. It has no unit.

**Result:** two heap sizes in tokens, the smaller first. The index 0 gives (0, 0).

**It fails when:** the larger heap does not fit in 64 bits (`NoValue`).

**Method:** The smaller heap is `k` times the golden ratio, rounded down. The larger heap is the smaller one plus `k`.
**Sources:** Wythoff (1907), A modification of the game of nim (not read: no source text was read for it); Berlekamp and others (1982), Winning Ways for your Mathematical Plays (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### is_wythoff_p_position

**In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.

**More detail:** The player to move loses when the two heaps form one of the pairs of [wythoff_pair](#wythoff_pair), in either order. For example the heaps 5 and 3 lose, and so does (0, 0). A result of true does not mean there is a winning move. It means that the player to move has none.

**How it fits:** If the answer is false, call [wythoff_winning_move](#wythoff_winning_move) to get a move.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. The order does not matter.

**Result:** true when the player to move loses. The position (0, 0) gives true.

**It fails when:** it never fails.

**Method:** It checks if the pair is one of the pairs from `wythoff_pair`.
**Sources:** Wythoff (1907), A modification of the game of nim (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### wythoff_winning_move

**In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.

**More detail:** A move takes tokens from one heap, or the same number from both heaps. The winning move goes to a losing pair of [wythoff_pair](#wythoff_pair). If there are several such moves, the code keeps the one that leaves the most tokens. For heaps 2 and 2 the result is `Some((2, 1))`: take one token from the second heap. The result gives the heap sizes that remain, in the order of the input, not the tokens removed.

**How it fits:** [is_wythoff_p_position](#is_wythoff_p_position) tells you first if a winning move exists.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1.

**Result:** the new heap sizes, in the same order as the input. The result is nothing when the position is already losing.

**It fails when:** it never fails.

**Method:** It finds a losing position that one move can reach, and it keeps the most tokens.
**Sources:** Wythoff (1907), A modification of the game of nim (not read: no source text was read for it); Berlekamp and others (1982), Winning Ways for your Mathematical Plays (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

## Thermographs

### thermograph_of_number

**In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.

**More detail:** The thermograph of a number is the simplest one: both walls are vertical lines at the value of the number. A whole number has the temperature -1, and another number `m / 2^k` has the temperature `-1 / 2^k`. A negative temperature is allowed. This library measures the temperature from -1. The result fails with `NoValue` when a coordinate does not fit a dyadic rational.

**How it fits:** It starts the work for [thermograph](#thermograph), which joins thermographs of options. [canonical_options](#canonical_options) gives the options of a number.

**Inputs:** `x`: a dyadic rational.

**Result:** a `Thermograph`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k.

**It fails when:** a coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`NoValue`).

**Method:** It builds two vertical walls at the value of the number.
**Sources:** Berlekamp and others (1982), Winning Ways for your Mathematical Plays (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### thermograph

**In plain words:** Builds the thermograph of a game from the thermographs of its left and right options. Use it to find the mean value and the temperature of a game.

**More detail:** The thermograph of a game `{left | right}` shows how its value moves as the cost of moving (the temperature) rises. The left wall is the best that Left can get, and the right wall is the best that Right can get. The code follows `LS(t) = max (RW(GL)(t) - t)` and `RS(t) = min (LW(GR)(t) + t)` until the walls meet. Above that point the line is vertical: the mast. For `{1 | -1}` the walls meet at the temperature 1 and the mast is 0. A game that hides a number, such as `{-5 | 5}`, gives `NoValue`. See [hot game](https://en.wikipedia.org/wiki/Hot_game).

**How it fits:** Build each option with [thermograph_of_number](#thermograph_of_number) or with this function. Read the result with [Thermograph.mast](#thermographmast) and [Thermograph.temperature](#thermographtemperature).

![Thermograph of the game {1 | -1}: the left wall and the right wall meet at temperature 1 and the mast has value 0](../images/thermograph-walls.svg)

**Inputs:** `left` and `right`: lists of thermographs. Neither list is empty.

**Result:** a `Thermograph` with a mast and a temperature.

**It fails when:** a list is empty (`InvalidInput` for `left`, then `right`). It fails with `NoValue` when the game hides a number (for example `{-5 | 5}`), a wall needs more than 32 points, or a value does not fit.

**Method:** It takes the best left walls and the best right walls of the options and follows them until they meet.
**Sources:** Berlekamp and others (1982), Winning Ways for your Mathematical Plays (not read: no source text was read for it); Siegel (2013), Combinatorial Game Theory (not read: no source text was read for it). Status: not complete: sources named but not read (read: none, locator missing) and no derivation in the method section.

### Thermograph.mast

**In plain words:** Gives the mean value of a game. Use it to see how much a game is worth on average.

**More detail:** The mast is the vertical line above the point where the walls meet. Its value is the [mean value](https://en.wikipedia.org/wiki/Average) of the game: how much the game is worth to Left on average when both players play on. For the number 2 the mast is 2, and for `{1 | -1}` it is 0.

**How it fits:** Get a `Thermograph` from [thermograph](#thermograph) or [thermograph_of_number](#thermograph_of_number). [Thermograph.temperature](#thermographtemperature) tells you where the mast starts.

**Inputs:** a `Thermograph`.

**Result:** the value of the mast, a dyadic rational. It is not a temperature.

**It fails when:** it never fails.

**Method:** It reads the value that is stored in the thermograph.

### Thermograph.temperature

**In plain words:** Gives the temperature of a game. This is the point where the two walls meet.

**More detail:** The temperature is the point where the left wall and the right wall meet. It shows how urgent a move is: a high value means that the player who moves first gains a lot. For the number 1/2 the temperature is -1/2, which is a negative value. See [hot game](https://en.wikipedia.org/wiki/Hot_game).

**How it fits:** Read the mast with [Thermograph.mast](#thermographmast). The walls end at this temperature: see [Thermograph.right_wall](#thermographright_wall).

**Inputs:** a `Thermograph`.

**Result:** the temperature, a dyadic rational. It can be negative.

**It fails when:** it never fails.

**Method:** It reads the value that is stored in the thermograph.

### Thermograph.left_wall

**In plain words:** Gives the points of the left wall. Use it to draw the thermograph.

**More detail:** Each point is a pair of the temperature and the value. The wall is a line that runs through the points from the lowest temperature to the one where the walls meet. For the number 2 the wall is the single point (-1, 2). The library keeps at most 32 points for a wall.

**How it fits:** [Thermograph.right_wall](#thermographright_wall) gives the other wall. [Thermograph.mast](#thermographmast) gives the vertical line above the last point.

**Inputs:** a `Thermograph`.

**Result:** a list of pairs (temperature, value). There are at most 32 pairs.

**It fails when:** it never fails.

**Method:** It reads the points that are stored in the thermograph.

### Thermograph.right_wall

**In plain words:** Gives the points of the right wall. Use it to draw the thermograph.

**More detail:** Each point is a pair of the temperature and the value. For the number 2 the wall is the single point (-1, 2). For `{1 | -1}` the points are (-1, -2) and (1, 0). The library keeps at most 32 points for a wall.

**How it fits:** [Thermograph.left_wall](#thermographleft_wall) gives the other wall. [Thermograph.temperature](#thermographtemperature) is the temperature of the last point.

**Inputs:** a `Thermograph`.

**Result:** a list of pairs (temperature, value). There are at most 32 pairs.

**It fails when:** it never fails.

**Method:** It reads the points that are stored in the thermograph.

## Exact fractions

### Dyadic::new

**In plain words:** Makes an exact fraction `m / 2^k`. Use it to give a number to the surreal and thermograph functions.

**More detail:** A [dyadic rational](https://en.wikipedia.org/wiki/Dyadic_rational) is a fraction with a power of 2 below the line. `Dyadic::new(num, exp)` means `num / 2^exp`. The library reduces it: `Dyadic::new(6, 3)` is 6/8, and it is stored as 3/4 (numerator 3, exponent 2). Such fractions are exact in binary, so the surreal and thermograph functions never round. The reduced power of 2 may not be above 62.

**How it fits:** Make the inputs of [birthday](#birthday), [simplest_between](#simplest_between) and [thermograph_of_number](#thermograph_of_number) with this function. For a whole number use [Dyadic::from_int](#dyadicfrom_int).

**Inputs:** `num`: the top of the fraction, a 64-bit signed whole number. `exp`: the power of 2 below the line, from 0 to 62.

**Result:** the fraction in lowest terms.

**It fails when:** the power is still above 62 after the fraction is reduced (`InvalidInput` for `exp`).

**Method:** It removes common factors of 2 until the top is odd or the power is 0.
**Sources:** Status: complete.

### Dyadic::from_int

**In plain words:** Makes an exact fraction from a whole number. Use it when you have an integer and a function wants a fraction.

**More detail:** A whole number is a dyadic rational with the exponent 0. `Dyadic::from_int(-3)` is -3, stored as -3 / 2^0. The function never fails, because every 64-bit whole number fits.

**How it fits:** For a fraction use [Dyadic::new](#dyadicnew). The result is the input of the surreal functions, for example [birthday](#birthday).

**Inputs:** `n`: a 64-bit signed whole number.

**Result:** the fraction `n / 1`.

**It fails when:** it never fails.

**Method:** It stores `n` with the power 0.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
