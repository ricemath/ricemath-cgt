# ricemath-cgt

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-cgt/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#vb)

`ricemath-cgt` is a library of exact answers for two-player games with no luck. In these games, two players take turns, and the player who cannot move loses. Think of a pile of coins: each player takes some coins in turn, and the one who takes the last coin wins. The library tells you who wins, which move to play, and what value a position has. It never rounds a result. When the library cannot give an exact answer, it says so and does not guess. Game designers, puzzle makers, students and researchers use it. For example, take three piles of 3, 4 and 5 coins. Call `nim_winning_move` with the list `[3, 4, 5]`. It tells you to reduce the first pile to 1 coin, and then the other player is in a losing position.

`ricemath-cgt` is the Rust crate of this library. It has these properties:

- Exact results only. It uses integer arithmetic, so the results are the same on every platform.
- `no_std`: disable the default `std` feature.
- No allocation: caller-provided buffers hold the output.
- No unsafe code: the crate forbids it.
- No dependencies.
- Exact values only: integers, nimbers and the dyadic type `Dyadic`. There is no `f32` or `f64` API.

## Words to know

- **Game position:** the state of a game at one moment, for example the piles of coins on the table.
- **Heap:** a pile of tokens (coins or stones). Players take tokens from heaps.
- **Normal play:** the player who makes the last move wins.
- **Misere play:** the player who makes the last move loses.
- **P-position:** a position where the player who must move loses, if the other player plays well. P means "previous player wins".
- **Nim:** a game with heaps. A move takes any number of tokens from one heap.
- **Nim sum:** the XOR of the heap sizes. XOR is a bit operation: each bit of the result is 1 when exactly one of the two bits is 1.
- **Nimber:** a whole number that is used as the value of a game position. Nimbers have their own addition (XOR) and their own multiplication.
- **Nim product:** the product of two nimbers under the nimber rules. It is not the usual product.
- **Grundy value:** the nimber that stands for a position. A position with Grundy value 0 is a P-position.
- **Mex:** the smallest whole number (0, 1, 2, ...) that is not in a given list.
- **Subtraction game:** a one-heap game where a move removes a number of tokens from a fixed list.
- **Octal game:** a game with heaps, where a code of octal digits (digits 0 to 7) says which moves are allowed.
- **Period:** the length of a pattern that repeats forever in a list of values.
- **Wythoff's game:** a game with two heaps. A move takes tokens from one heap, or the same number from both heaps.
- **Hackenbush:** a game where players cut edges of a drawing and remove everything that is no longer joined to the ground.
- **Surreal number:** a number that is made from the games of two players. This library uses the finite ones, which are fractions with a power of 2 below the fraction line.
- **Dyadic rational:** a fraction `m / 2^k`, for example 3/8. The library stores such fractions exactly.
- **Birthday:** the day on which a surreal number is made. The number 0 is made on day 0.
- **Sign expansion:** the path of up (+1) and down (-1) steps that leads from 0 to a surreal number.
- **Thermograph:** a picture of how a game changes when the players must move. It has a left wall and a right wall.
- **Mast:** the value of a game where the walls are vertical lines. It is the mean value of the game.
- **Temperature:** the point where the left wall and the right wall meet.

## Install

Run this command in your project:

```sh
cargo add ricemath-cgt
```

Or add this line to the `[dependencies]` table of `Cargo.toml`:

```toml
ricemath-cgt = "0.1"
```

- Supported Rust versions: 1.85 or later (edition 2024).
- Supported platforms: all platforms that Rust supports, also targets without an operating system (`no_std`).
- For `no_std`, disable the default `std` feature: `ricemath-cgt = { version = "0.1", default-features = false }`. Caller-provided buffers work in both modes.
- The package name is `ricemath-cgt`. Rust code imports `ricemath_cgt`.

Import line for a function, for example:

```text
use ricemath_cgt::nim_winning_move;
```

Other languages: see the Languages line at the top. For JavaScript (Node 22 or later), run `npm install @ricemath/cgt`. For Python, run `pip install pyrmathcgt`. For Perl, run `cpanm Math::RiceMath::Cgt`; see [docs/perl.md](docs/perl.md). For Ada, run `alr with ricemath_cgt`; see [docs/ada.md](docs/ada.md). Go, C, MATLAB and Octave, and Excel are not in a package registry. Build them from a checkout, as [docs/go.md](https://github.com/ricemath/ricemath-cgt/blob/main/docs/go.md) and the other pages of the repository give it.

## Quick start

This program gets a result. It finds a winning move in normal-play nim. The tuple holds the heap index and the new token count. `None` means that no winning move exists.

```rust
use ricemath_cgt::nim_winning_move;

fn main() {
    let mut heaps = [1_u64, 2];
    let winning_move = nim_winning_move(&heaps);
    println!("winning move: {winning_move:?}");
    if let Some((index, remaining)) = winning_move {
        heaps[index] = remaining;
    }
    println!("heaps after the move: {heaps:?}");
    println!("move for the other player: {:?}", nim_winning_move(&heaps));
}
```

Printed result:

```text
winning move: Some((1, 1))
heaps after the move: [1, 1]
move for the other player: None
```

This program shows an error. The inverse of the nimber 0 does not exist, so the function gives `InvalidInput`.

```rust
use ricemath_cgt::{Error, nim_inverse};

fn main() {
    match nim_inverse(0) {
        Ok(value) => println!("inverse: {value}"),
        Err(Error::InvalidInput { name, reason }) => println!("wrong input {name}: {reason}"),
        Err(other) => println!("error: {other}"),
    }
}
```

Printed result:

```text
wrong input a: the nimber 0 has no inverse
```

## Functions

Every function gives an exact result. No function uses physical units. Heap sizes count tokens, and indices count entries. Periods count heap sizes, and birthdays count days. Game values and temperatures have no unit. A nimber is a field element, not an ordinary integer product. `P` means a losing position for the player to move.

A function that can fail returns `Result<_, Error>`. The crate has no `f32` or `f64` API, so each section covers one function for all inputs.

This index links each function to its section:

| Function | What it does |
|---|---|
| [`nim_product`](#nim_product) | Multiplies two nimbers by the nimber rules. |
| [`nim_square`](#nim_square) | Gives the nim product of a nimber with itself. |
| [`nim_power`](#nim_power) | Multiplies a nimber by itself `e` times under the nimber rules. |
| [`nim_inverse`](#nim_inverse) | Finds the nimber that gives 1 when you multiply it with `a`. |
| [`nim_sqrt`](#nim_sqrt) | Finds the square root of a nimber. |
| [`nim_trace`](#nim_trace) | Reduces a nimber to a single bit, 0 or 1. |
| [`nim_order`](#nim_order) | Tells you how many times you must multiply a nimber by itself to get 1. |
| [`nim_winning_move`](#nim_winning_move) | Tells you which heap to reduce, and to what size, so that you win at nim. |
| [`misere_nim_is_p_position`](#misere_nim_is_p_position) | Tells you if the player to move loses at nim when the last token loses. |
| [`moore_nim_is_p_position`](#moore_nim_is_p_position) | Tells you if the player to move loses at Moore's nim. |
| [`subtraction_grundy`](#subtraction_grundy) | Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. |
| [`subtraction_period`](#subtraction_period) | Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. |
| [`octal_grundy`](#octal_grundy) | Gives the Grundy value of each heap size in an octal game. |
| [`octal_period`](#octal_period) | Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. |
| [`birthday`](#birthday) | Tells you on which day a surreal number is made. |
| [`simplest_between`](#simplest_between) | Finds the simplest surreal number between two bounds. |
| [`sign_expansion`](#sign_expansion) | Writes a surreal number as a path of up and down steps from 0. |
| [`from_sign_expansion`](#from_sign_expansion) | Turns a path of up and down steps back into a surreal number. |
| [`canonical_options`](#canonical_options) | Gives the left and right options that build a surreal number in its simplest form. |
| [`blue_red_string_value`](#blue_red_string_value) | Gives the value of a stalk of blue and red edges. |
| [`green_tree_value`](#green_tree_value) | Gives the nimber of a green tree. |
| [`wythoff_pair`](#wythoff_pair) | Gives the `k`-th losing position of Wythoff's game. |
| [`is_wythoff_p_position`](#is_wythoff_p_position) | Tells you if the player to move loses at Wythoff's game. |
| [`wythoff_winning_move`](#wythoff_winning_move) | Tells you what heap sizes to leave so that you win at Wythoff's game. |
| [`thermograph_of_number`](#thermograph_of_number) | Builds the thermograph of a surreal number. |
| [`thermograph`](#thermograph) | Builds the thermograph of a game from the thermographs of its left and right options. |

The crate has 37 specified functions. The crate root re-exports 26 functions of the original release 0.1.0. These are the functions of the sections below. The crate also exports `Dyadic`, `Error`, `Thermograph`, `MAX_POINTS` and `VERSION`.

Eleven more functions are in their modules, not at the crate root: `nimfield::{nim_discrete_log, nim_is_primitive, nim_product_128, nim_square_128, nim_power_128, nim_inverse_128}`, `nimpos::{staircase_nim_winning_move, lasker_nim_grundy, lasker_nim_is_p_position}`, `octal::hex_grundy` and `hackenbush::green_graph_value`. They cover hexadecimal games, Green Hackenbush on general graphs, the nim discrete logarithm and nimbers below `2^128`.

The C header `capi/include/ricemath_cgt.h` declares 39 exports: 36 of the 37 specified functions (all but `thermograph`) and 3 helpers. The original C release had 25 functions.

Guides with more detail:

- [Multiply, invert and take square roots of nimbers](https://github.com/ricemath/ricemath-cgt/blob/main/docs/guide/nimber-arithmetic.md): field operations, trace and multiplicative order.
- [Find winning nim moves and test nim variants](https://github.com/ricemath/ricemath-cgt/blob/main/docs/guide/nim-winning-moves.md): normal play, Bouton's misere rule and Moore's Nim_k.
- [Compute subtraction-game Grundy values and periods](https://github.com/ricemath/ricemath-cgt/blob/main/docs/guide/subtraction-game-grundy-values.md): mex recurrence and window cycle detection.
- [Compute octal-game Grundy values and certified periods](https://github.com/ricemath/ricemath-cgt/blob/main/docs/guide/octal-game-grundy-values.md): Kayles, Dawson's Kayles and the Guy-Smith periodicity theorem.
- [Work with finite-birthday surreal numbers](https://github.com/ricemath/ricemath-cgt/blob/main/docs/guide/surreal-numbers.md): dyadic rationals, birthdays, sign expansions and canonical options.
- [Evaluate Hackenbush strings and trees](https://github.com/ricemath/ricemath-cgt/blob/main/docs/guide/hackenbush-values.md): Berlekamp's Blue-Red rule and the Green-tree colon principle.
- [Find Wythoff P-positions and winning moves](https://github.com/ricemath/ricemath-cgt/blob/main/docs/guide/wythoff-winning-moves.md): complementary Beatty sequences with integer square roots.
- [Construct thermographs from game options](https://github.com/ricemath/ricemath-cgt/blob/main/docs/guide/thermograph-mean-and-temperature.md): exact mast (mean), temperature and walls.

The [guide index](https://github.com/ricemath/ricemath-cgt/blob/main/docs/guide/index.md) maps each question to a function.

### `nim_product`

- **In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.
- **Call:**

  ```rust
  pub fn nim_product(a: u64, b: u64) -> u64
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `u64` | none | a nimber | 0 to 2^64 - 1 |
  | `b` | `u64` | none | a nimber | 0 to 2^64 - 1 |

- **Result:** `u64`, no unit. the nim product, a whole number from 0 to 2^64 - 1.
- **Errors:** none. This function never gives an error.
- **Example:**

  ```rust
  use ricemath_cgt::nim_product;
  println!("{}", nim_product(2, 3));
  ```

  Printed result:

  ```text
  1
  ```

- **Method:** It splits each number in two halves and multiplies the halves with the nimber rules.

### `nim_square`

- **In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.
- **Call:**

  ```rust
  pub fn nim_square(a: u64) -> u64
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `u64` | none | a nimber | 0 to 2^64 - 1 |

- **Result:** `u64`, no unit. the nim square, a whole number from 0 to 2^64 - 1.
- **Errors:** none. This function never gives an error.
- **Example:**

  ```rust
  use ricemath_cgt::nim_square;
  println!("{}", nim_square(2));
  ```

  Printed result:

  ```text
  3
  ```

- **Method:** It calls the nim product with the same number twice.

### `nim_power`

- **In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.
- **Call:**

  ```rust
  pub fn nim_power(a: u64, e: u64) -> u64
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `u64` | none | a nimber | 0 to 2^64 - 1 |
  | `e` | `u64` | none | the exponent | 0 to 2^64 - 1 |

- **Result:** `u64`, no unit. the nim power. An exponent of 0 gives 1, also when `a` is 0.
- **Errors:** none. This function never gives an error.
- **Example:**

  ```rust
  use ricemath_cgt::nim_power;
  println!("{}", nim_power(2, 3));
  ```

  Printed result:

  ```text
  1
  ```

- **Method:** It squares and multiplies along the bits of the exponent.

### `nim_inverse`

- **In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.
- **Call:**

  ```rust
  pub fn nim_inverse(a: u64) -> Result<u64, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `u64` | none | a nimber | 1 to 2^64 - 1 |

- **Result:** `Result<u64, Error>`. The `Ok` value has no unit. the nimber `x` with `a` times `x` equal to 1.
- **Errors:**
  - `Error::InvalidInput` named `a`. Cause: `a` is 0. Correct it: pass a nimber above 0.
- **Example:**

  ```rust
  use ricemath_cgt::nim_inverse;
  println!("{:?}", nim_inverse(2));
  ```

  Printed result:

  ```text
  Ok(3)
  ```

- **Method:** It raises `a` to the power 2^64 - 2.

`Error` is the error type of the crate. It is `#[non_exhaustive]`, so a `match` needs a catch-all arm. It has two variants:

- `Error::InvalidInput { name, reason }`: an input is wrong. `name` (`&'static str`) is the name of the first wrong argument, in argument order. `reason` (`&'static str`) says what is wrong.
- `Error::NoValue { reason }`: the input is valid, but the exact result does not exist or does not fit. `reason` (`&'static str`) says why.

`Error` implements `Display` and `core::error::Error`.

### `nim_sqrt`

- **In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.
- **Call:**

  ```rust
  pub fn nim_sqrt(a: u64) -> u64
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `u64` | none | a nimber | 0 to 2^64 - 1 |

- **Result:** `u64`, no unit. the nimber whose nim square is `a`.
- **Errors:** none. This function never gives an error.
- **Example:**

  ```rust
  use ricemath_cgt::nim_sqrt;
  println!("{}", nim_sqrt(3));
  ```

  Printed result:

  ```text
  2
  ```

- **Method:** It raises `a` to the power 2^63, which undoes squaring.

### `nim_trace`

- **In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.
- **Call:**

  ```rust
  pub fn nim_trace(a: u64) -> u64
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `u64` | none | a nimber | 0 to 2^64 - 1 |

- **Result:** `u64`, no unit. The value is 0 or 1. 0 or 1, as a whole number.
- **Errors:** none. This function never gives an error.
- **Example:**

  ```rust
  use ricemath_cgt::nim_trace;
  println!("{}", nim_trace(2));
  ```

  Printed result:

  ```text
  0
  ```

- **Method:** It adds (XOR) the 64 powers `a`, `a` squared, `a` to the power 4, and so on.

### `nim_order`

- **In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.
- **Call:**

  ```rust
  pub fn nim_order(a: u64) -> Result<u64, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `u64` | none | a nimber | 1 to 2^64 - 1 |

- **Result:** `Result<u64, Error>`. The `Ok` value is a count of multiplications. the smallest exponent `e` above 0 with `a` to the power `e` equal to 1.
- **Errors:**
  - `Error::InvalidInput` named `a`. Cause: `a` is 0. Correct it: pass a nimber above 0.
- **Example:**

  ```rust
  use ricemath_cgt::nim_order;
  println!("{:?}", nim_order(2));
  ```

  Printed result:

  ```text
  Ok(3)
  ```

- **Method:** It starts from 2^64 - 1 and removes each prime factor that is not needed.

### `nim_winning_move`

- **In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.
- **Call:**

  ```rust
  pub fn nim_winning_move(heaps: &[u64]) -> Option<(usize, u64)>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `heaps` | `&[u64]` | tokens | the size of each heap | each 0 to 2^64 - 1; any length |

- **Result:** `Option<(usize, u64)>`: the heap index, counted from 0, and the new size of that heap in tokens. `None` means that you are already in a losing position. the heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take.
- **Errors:** none. This function never gives an error.
- **Example:**

  ```rust
  use ricemath_cgt::nim_winning_move;
  println!("{:?}", nim_winning_move(&[3, 4, 5]));
  ```

  Printed result:

  ```text
  Some((0, 1))
  ```

- **Method:** It computes the nim sum and finds the first heap that can be reduced to cancel it.

### `misere_nim_is_p_position`

- **In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.
- **Call:**

  ```rust
  pub fn misere_nim_is_p_position(heaps: &[u64]) -> bool
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `heaps` | `&[u64]` | tokens | the size of each heap | each 0 to 2^64 - 1; any length |

- **Result:** `bool`, no unit. true when the player to move loses, and false if not. An empty list gives false.
- **Errors:** none. This function never gives an error.
- **Example:**

  ```rust
  use ricemath_cgt::misere_nim_is_p_position;
  println!("{}", misere_nim_is_p_position(&[1, 1, 1]));
  ```

  Printed result:

  ```text
  true
  ```

- **Method:** It uses Bouton's rule: when all heaps hold at most 1 token, an odd count of 1-heaps loses; if not, a nim sum of 0 loses.

### `moore_nim_is_p_position`

- **In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.
- **Call:**

  ```rust
  pub fn moore_nim_is_p_position(heaps: &[u64], k: u32) -> Result<bool, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `heaps` | `&[u64]` | tokens | the size of each heap | each 0 to 2^64 - 1; any length |
  | `k` | `u32` | heaps | how many heaps one move may touch | 1 to 2^32 - 1 |

- **Result:** `Result<bool, Error>`. true when the player to move loses. An empty list gives true.
- **Errors:**
  - `Error::InvalidInput` named `k`. Cause: `k` is 0. Correct it: pass `k` of 1 or more.
- **Example:**

  ```rust
  use ricemath_cgt::moore_nim_is_p_position;
  println!("{:?}", moore_nim_is_p_position(&[1, 2, 3], 1));
  ```

  Printed result:

  ```text
  Ok(true)
  ```

- **Method:** It counts the 1-bits in each bit place over all heaps and checks that each count divides by `k + 1`.

### `subtraction_grundy`

- **In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.
- **Call:**

  ```rust
  pub fn subtraction_grundy(set: &[u32], out: &mut [u32]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `set` | `&[u32]` | tokens | the allowed numbers of tokens to remove | not empty; strictly increasing; each 1 to 64 |
  | `out` | `&mut [u32]` | none (Grundy values) | the list to fill; entry `n` is the value for a heap of `n` tokens | any length, also empty |

- **Result:** `Result<(), Error>`. The result holds no value. The function fills `out`. nothing, but `out` is filled. Each value is at most the length of `set`.
- **Errors:**
  - `Error::InvalidInput` named `set`. Cause: `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64. Correct it: pass a valid set.
  - `Error::NoValue`. Cause: a value does not fit. Correct it: use another set.
- **Example:**

  ```rust
  use ricemath_cgt::subtraction_grundy;
  let mut out = [0_u32; 8];
  subtraction_grundy(&[1, 2, 3], &mut out).unwrap();
  println!("{:?}", out);
  ```

  Printed result:

  ```text
  [0, 1, 2, 3, 0, 1, 2, 3]
  ```

- **Method:** It computes each value as the mex of the values of the heaps that one move reaches.

### `subtraction_period`

- **In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.
- **Call:**

  ```rust
  pub fn subtraction_period(set: &[u32]) -> Result<(usize, usize), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `set` | `&[u32]` | tokens | the allowed numbers of tokens to remove | not empty; strictly increasing; each 1 to 64 |

- **Result:** `Result<(usize, usize), Error>`. The pair is the start of the repeat and the length of the repeat, both in heap sizes. two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes.
- **Errors:**
  - `Error::InvalidInput` named `set`. Cause: `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64. Correct it: pass a valid set.
  - `Error::NoValue`. Cause: the search takes more than 2^24 steps. Correct it: use another set.
- **Example:**

  ```rust
  use ricemath_cgt::subtraction_period;
  println!("{:?}", subtraction_period(&[1, 2, 3]));
  ```

  Printed result:

  ```text
  Ok((0, 4))
  ```

- **Method:** It follows the sequence in a window of fixed width until a window repeats.

### `octal_grundy`

- **In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.
- **Call:**

  ```rust
  pub fn octal_grundy(code: &str, out: &mut [u32]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `code` | `&str` | none | the rule code, for example `0.77` | `0.`, then 1 to 32 digits from 0 to 7; the last digit is not 0 |
  | `out` | `&mut [u32]` | none (Grundy values) | the list to fill; entry `n` is the value for a heap of `n` tokens | any length, also empty |

- **Result:** `Result<(), Error>`. The result holds no value. The function fills `out`. nothing, but `out` is filled.
- **Errors:**
  - `Error::InvalidInput` named `code`. Cause: no `0.` start, a wrong number of digits, a wrong digit, or a last digit of 0. Correct it: write a valid code.
  - `Error::NoValue`. Cause: a value reaches 8192. Correct it: use a shorter `out`.
- **Example:**

  ```rust
  use ricemath_cgt::octal_grundy;
  let mut out = [0_u32; 8];
  octal_grundy("0.77", &mut out).unwrap();
  println!("{:?}", out);
  ```

  Printed result:

  ```text
  [0, 1, 2, 3, 1, 4, 3, 2]
  ```

- **Method:** It computes each value as the mex of the values of the positions that the code allows.

### `octal_period`

- **In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.
- **Call:**

  ```rust
  pub fn octal_period(code: &str, out: &mut [u32]) -> Result<Option<(usize, usize)>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `code` | `&str` | none | the rule code, for example `0.77` | `0.`, then 1 to 32 digits from 0 to 7; the last digit is not 0 |
  | `out` | `&mut [u32]` | none (Grundy values) | the list to fill; a longer list gives more proof | any length |

- **Result:** `Result<Option<(usize, usize)>, Error>`. The pair is the start of the repeat and its length, both in heap sizes. `None` means that the list is too short to prove a repeat. the start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists.
- **Errors:**
  - `Error::InvalidInput` named `code`. Cause: no `0.` start, a wrong number of digits, a wrong digit, or a last digit of 0. Correct it: write a valid code.
  - `Error::NoValue`. Cause: a value reaches 8192. Correct it: use a shorter `out`.
- **Example:**

  ```rust
  use ricemath_cgt::octal_period;
  let mut out = [0_u32; 64];
  println!("{:?}", octal_period("0.77", &mut out));
  ```

  Printed result:

  ```text
  Ok(None)
  ```

- **Method:** It fills the list and looks for the smallest repeat that the octal periodicity theorem proves.

### `birthday`

- **In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.
- **Call:**

  ```rust
  pub fn birthday(x: Dyadic) -> u64
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Dyadic` | none | a dyadic rational `m / 2^k` | `m` a 64-bit signed whole number; `k` 0 to 62 |

- **Result:** `u64`, in days. the birthday, a whole number of days. Zero has birthday 0.
- **Errors:** none. This function never gives an error.
- **Example:**

  ```rust
  use ricemath_cgt::{Dyadic, birthday};
  let x = Dyadic::new(3, 2).unwrap();
  println!("{}", birthday(x));
  ```

  Printed result:

  ```text
  3
  ```

- **Method:** An integer has its absolute value as birthday; any other number has the floor of its absolute value, plus 1, plus `k`.

`Dyadic` is an exact fraction `m / 2^k`, in lowest terms. It has no public fields. Use these parts:

- `numerator()` gives `m`, an `i64`.
- `exponent()` gives `k`, a `u32`. The largest `k` is `Dyadic::MAX_EXP`, which is 62.
- `Dyadic::new(num, exp)` makes a fraction. It gives `InvalidInput` for `exp` when `exp` is still above 62 after the fraction is reduced.
- `Dyadic::from_int(n)` makes a fraction from a whole number. It never fails.
- `Dyadic::ZERO` and `Dyadic::ONE` are two constants.
- Arithmetic outside the type gives `NoValue`. The `checked_*` methods return `Option`. The `try_*` methods return `Result`.
- `Dyadic` implements `Display`. The value 3/4 prints as `3/4`.

### `simplest_between`

- **In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.
- **Call:**

  ```rust
  pub fn simplest_between(lo: Option<Dyadic>, hi: Option<Dyadic>) -> Result<Dyadic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lo` | `Option<Dyadic>` | none | the lower bound; `None` means no bound | below `hi` when both exist |
  | `hi` | `Option<Dyadic>` | none | the upper bound; `None` means no bound | above `lo` when both exist |

- **Result:** `Result<Dyadic, Error>`. The `Ok` value has no unit. the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0.
- **Errors:**
  - `Error::InvalidInput` named `hi`. Cause: both bounds exist and `lo` is not below `hi`. Correct it: pass `lo` below `hi`.
  - `Error::NoValue`. Cause: the answer does not fit a dyadic rational. Correct it: use other bounds.
- **Example:**

  ```rust
  use ricemath_cgt::{Dyadic, simplest_between};
  let lo = Dyadic::from_int(1);
  let hi = Dyadic::from_int(3);
  println!("{:?}", simplest_between(Some(lo), Some(hi)));
  ```

  Printed result:

  ```text
  Ok(Dyadic { num: 2, exp: 0 })
  ```

- **Method:** It searches the integers and then the halves, quarters and so on, until a number lies in the range.

### `sign_expansion`

- **In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.
- **Call:**

  ```rust
  pub fn sign_expansion(x: Dyadic, out: &mut [i8]) -> Result<usize, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Dyadic` | none | a dyadic rational | any value |
  | `out` | `&mut [i8]` | none | the list of signs to fill | at least `birthday(x)` places |

- **Result:** `Result<usize, Error>`. The `Ok` value is the count of signs written. Each sign is +1 or -1. the count of signs written. The signs are +1 or -1.
- **Errors:**
  - `Error::InvalidInput` named `out`. Cause: `out` is too short. The function writes nothing. Correct it: pass a list of at least `birthday(x)` places.
- **Example:**

  ```rust
  use ricemath_cgt::{Dyadic, sign_expansion};
  let x = Dyadic::new(3, 2).unwrap();
  let mut out = [0_i8; 8];
  let count = sign_expansion(x, &mut out).unwrap();
  println!("{:?}", &out[..count]);
  ```

  Printed result:

  ```text
  [1, -1, 1]
  ```

- **Method:** It walks from 0 to `x` in the tree of surreal numbers and records each step.

### `from_sign_expansion`

- **In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.
- **Call:**

  ```rust
  pub fn from_sign_expansion(signs: &[i8]) -> Result<Dyadic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `signs` | `&[i8]` | none | the path of steps | each entry +1 or -1; any length; empty means 0 |

- **Result:** `Result<Dyadic, Error>`. The `Ok` value has no unit. the dyadic rational at the end of the path.
- **Errors:**
  - `Error::InvalidInput` named `signs`. Cause: an entry is not +1 or -1. Correct it: use only +1 and -1.
  - `Error::NoValue`. Cause: the result does not fit a dyadic rational. Correct it: use a shorter path.
- **Example:**

  ```rust
  use ricemath_cgt::from_sign_expansion;
  println!("{}", from_sign_expansion(&[1, -1, 1]).unwrap());
  ```

  Printed result:

  ```text
  3/4
  ```

- **Method:** It walks from 0 in the tree of surreal numbers and follows each sign.

### `canonical_options`

- **In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.
- **Call:**

  ```rust
  pub fn canonical_options(x: Dyadic) -> (Option<Dyadic>, Option<Dyadic>)
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Dyadic` | none | a dyadic rational | any value |

- **Result:** `(Option<Dyadic>, Option<Dyadic>)`: the left option and the right option. `None` means that a side has no option. a pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero.
- **Errors:** none. This function never gives an error.
- **Example:**

  ```rust
  use ricemath_cgt::{Dyadic, canonical_options};
  let x = Dyadic::new(3, 2).unwrap();
  let (left, right) = canonical_options(x);
  println!("{left:?} {right:?}");
  ```

  Printed result:

  ```text
  Some(Dyadic { num: 1, exp: 1 }) Some(Dyadic { num: 1, exp: 0 })
  ```

- **Method:** For `m / 2^k` with `k` at least 1, the options are `x` minus `1 / 2^k` and `x` plus `1 / 2^k`.

### `blue_red_string_value`

- **In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.
- **Call:**

  ```rust
  pub fn blue_red_string_value(blue: &[bool]) -> Result<Dyadic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `blue` | `&[bool]` | none | the edge colours from the ground up; `true` is blue, `false` is red | any length, also empty |

- **Result:** `Result<Dyadic, Error>`. The `Ok` value is the exact game value, with no unit. the exact value, a dyadic rational. An empty list gives 0.
- **Errors:**
  - `Error::NoValue`. Cause: the value does not fit a dyadic rational. Correct it: use a shorter stalk.
- **Example:**

  ```rust
  use ricemath_cgt::blue_red_string_value;
  println!("{}", blue_red_string_value(&[true, false]).unwrap());
  ```

  Printed result:

  ```text
  1/2
  ```

- **Method:** It uses Berlekamp's rule: the first run of one colour counts whole, and each later edge counts half as much as the one before.

### `green_tree_value`

- **In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.
- **Call:**

  ```rust
  pub fn green_tree_value(parent: &[u32]) -> Result<u64, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `parent` | `&[u32]` | vertex index | entry `i - 1` is the parent of vertex `i`; vertex 0 is the ground | each parent below its vertex; at most 256 edges |

- **Result:** `Result<u64, Error>`. The `Ok` value is a nimber with no unit. the nimber of the tree. An empty list gives 0.
- **Errors:**
  - `Error::InvalidInput` named `parent`. Cause: a parent index is not below its vertex, or there are more than 256 edges. Correct it: fix the list.
  - `Error::NoValue`. Cause: a value does not fit. Correct it: use a smaller tree.
- **Example:**

  ```rust
  use ricemath_cgt::green_tree_value;
  println!("{:?}", green_tree_value(&[0, 1]));
  ```

  Printed result:

  ```text
  Ok(2)
  ```

- **Method:** It uses the colon principle: the value of a vertex is the nim sum of the values of its children, each plus 1.

### `wythoff_pair`

- **In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.
- **Call:**

  ```rust
  pub fn wythoff_pair(k: u64) -> Result<(u64, u64), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `u64` | none | the index of the pair | 0 to 2^64 - 1 |

- **Result:** `Result<(u64, u64), Error>`. The pair holds two heap sizes in tokens, the smaller first. two heap sizes in tokens, the smaller first. The index 0 gives (0, 0).
- **Errors:**
  - `Error::NoValue`. Cause: the larger heap does not fit in 64 bits. Correct it: use a smaller `k`.
- **Example:**

  ```rust
  use ricemath_cgt::wythoff_pair;
  println!("{:?}", wythoff_pair(3));
  ```

  Printed result:

  ```text
  Ok((4, 7))
  ```

- **Method:** The smaller heap is `k` times the golden ratio, rounded down. The larger heap is the smaller one plus `k`.

### `is_wythoff_p_position`

- **In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.
- **Call:**

  ```rust
  pub fn is_wythoff_p_position(a: u64, b: u64) -> bool
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `u64` | tokens | the size of one heap | 0 to 2^64 - 1 |
  | `b` | `u64` | tokens | the size of the other heap | 0 to 2^64 - 1 |

- **Result:** `bool`, no unit. true when the player to move loses. The position (0, 0) gives true.
- **Errors:** none. This function never gives an error.
- **Example:**

  ```rust
  use ricemath_cgt::is_wythoff_p_position;
  println!("{}", is_wythoff_p_position(3, 5));
  ```

  Printed result:

  ```text
  true
  ```

- **Method:** It checks if the pair is one of the pairs from `wythoff_pair`.

### `wythoff_winning_move`

- **In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.
- **Call:**

  ```rust
  pub fn wythoff_winning_move(a: u64, b: u64) -> Option<(u64, u64)>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `u64` | tokens | the size of the first heap | 0 to 2^64 - 1 |
  | `b` | `u64` | tokens | the size of the second heap | 0 to 2^64 - 1 |

- **Result:** `Option<(u64, u64)>`: the new heap sizes in tokens, in the same order as the input. `None` means that the position is already losing. the new heap sizes, in the same order as the input. The result is nothing when the position is already losing.
- **Errors:** none. This function never gives an error.
- **Example:**

  ```rust
  use ricemath_cgt::wythoff_winning_move;
  println!("{:?}", wythoff_winning_move(2, 2));
  ```

  Printed result:

  ```text
  Some((2, 1))
  ```

- **Method:** It finds a losing position that one move can reach, and it keeps the most tokens.

### `thermograph_of_number`

- **In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.
- **Call:**

  ```rust
  pub fn thermograph_of_number(x: Dyadic) -> Result<Thermograph, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Dyadic` | none | a dyadic rational | any value |

- **Result:** `Result<Thermograph, Error>`. a `Thermograph`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k.
- **Errors:**
  - `Error::NoValue`. Cause: a coordinate does not fit a dyadic rational, or a wall needs more than 32 points. Correct it: use a number with a smaller exponent.
- **Example:**

  ```rust
  use ricemath_cgt::{Dyadic, thermograph_of_number};
  let g = thermograph_of_number(Dyadic::from_int(2)).unwrap();
  println!("{} {}", g.mast(), g.temperature());
  ```

  Printed result:

  ```text
  2 -1
  ```

- **Method:** It builds two vertical walls at the value of the number.

`Thermograph` is the thermograph of a game. It has no public fields. Use these methods:

- `mast()` gives the mast, a `Dyadic`. It is the mean value of the game.
- `temperature()` gives the temperature, a `Dyadic`. It is where the two walls meet.
- `left_wall()` gives the points of the left wall, a `&[[Dyadic; 2]]`. Each point is `[temperature, value]`.
- `right_wall()` gives the points of the right wall, in the same form.
- A wall has at most `MAX_POINTS` points. `MAX_POINTS` is 32.

### `thermograph`

- **In plain words:** Builds the thermograph of a game from the thermographs of its left and right options. Use it to find the mean value and the temperature of a game.
- **Call:**

  ```rust
  pub fn thermograph(left: &[Thermograph], right: &[Thermograph]) -> Result<Thermograph, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `left` | `&[Thermograph]` | none | the thermographs of the left options | not empty |
  | `right` | `&[Thermograph]` | none | the thermographs of the right options | not empty |

- **Result:** `Result<Thermograph, Error>`. The `Ok` value has a mast and a temperature. a `Thermograph` with a mast and a temperature.
- **Errors:**
  - `Error::InvalidInput` named `left` or `right`. Cause: a list is empty. Correct it: pass at least one option on each side.
  - `Error::NoValue`. Cause: the game hides a number (for example `{-5 | 5}`), a wall needs more than 32 points, or a value does not fit. Correct it: use another game.
- **Example:**

  ```rust
  use ricemath_cgt::{Dyadic, thermograph, thermograph_of_number};
  let left = thermograph_of_number(Dyadic::ONE).unwrap();
  let right = thermograph_of_number(Dyadic::from_int(-1)).unwrap();
  let game = thermograph(&[left], &[right]).unwrap();
  println!("{} {}", game.mast(), game.temperature());
  ```

  Printed result:

  ```text
  0 1
  ```

- **Method:** It takes the best left walls and the best right walls of the options and follows them until they meet.

## Errors

`Error` is non-exhaustive. `InvalidInput { name, reason }` names the first invalid argument, in argument order. `NoValue { reason }` tells that a result does not exist, is larger than a supported bound or overflows. The section of `nim_inverse` describes both variants.

- Nim inverse and order reject zero as `InvalidInput` named `a`. Moore's Nim_k rejects `k = 0`.
- A subtraction set must be nonempty, strictly increasing and in `1..=64`. If not, `InvalidInput` names `set`. The period search stops after `2^24` steps and can return `NoValue`.
- An octal code must be `0.` and then 1 to 32 octal digits, with a nonzero last digit. If not, `InvalidInput` names `code`. A Grundy value of 8192 gives `NoValue`.
- Surreal bounds with `lo >= hi` give `InvalidInput` named `hi`. A sign that is not +1 or -1 names `signs`. A short sign buffer names `out`. A result that the type cannot hold gives `NoValue`.
- A Green tree has at most 256 edges and needs `parent[i - 1] < i`. If not, `InvalidInput` names `parent`. Blue-Red values and Wythoff pairs outside their result types give `NoValue`.
- Both thermograph option lists must be nonempty. If not, `InvalidInput` names `left` or `right`. Walls with more than 32 points give `NoValue`.
- Hidden numbers: `thermograph` builds scaffolds for temperatures `t >= -1` only. A form whose scaffolds do not meet at `t = -1` hides a number, for example `{-5 | 5} = 0` or `{1 | 5} = 2`. Such a form gives `NoValue`. It does not return the mast of the hidden number.

For Grundy functions, the length of the output buffer sets the calculated prefix. An empty output is valid. A heap list can be empty and can contain heaps of size zero. `None` from a move search is a usual result, not an error.

## Number types

- Nimbers are `u64` values (and `u128` in the module functions). A nimber is not an ordinary integer: it has its own addition (XOR) and multiplication.
- Heap sizes, token counts and indices are `u64`, `u32` or `usize` whole numbers.
- Grundy values are `u32` whole numbers. Signs are `i8` values, +1 or -1.
- `Dyadic` stores `m / 2^k` in lowest terms, with `m: i64` and `k <= 62`. `Dyadic::new` rejects a larger exponent. See the section of `birthday`.
- `Thermograph` holds a mast, a temperature and two walls. See the section of `thermograph_of_number`.
- All values are exact. The crate has no `f32` or `f64` API.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-cgt/blob/main/docs/validation-report.json) covers 26 functions with 1961 test rows: 1840 rows with a correct output and 121 rows with an expected error.

- A first check uses Python integers and fractions. It compares every output field for equality, with no floating-point tolerance.
- A second check uses separate methods, for example brute force, independent recurrences and pointwise wall evaluation.
- A third check uses the library mpmath on 29 Wythoff pairs.
- The largest error is 0. Every compared value was equal. The thermograph tests check the scaffold definition. No independent game engine checked the cooling definition.
- Speed and floating-point accuracy are not measured.

## Sources

- The code is written new from the mathematical definitions. It copies no other library.
- Methods: the half split of the nim product, the window cycle search for subtraction games, the certificate search for octal games, integer evaluation of the Wythoff pairs and the breakpoint construction of thermographs.
- Books and papers give the theory: Berlekamp, Conway and Guy; Conway; Siegel; Bouton; Moore; Wythoff; Guy and Smith; Lenstra. The authors did not read these texts. Each citation in the table of PROVENANCE.md has the value `none` in its "Read" column.
- mpmath 1.3.0 (BSD-3-Clause) gave test values for the Wythoff pairs. Its source was not read.

See [PROVENANCE.md](https://github.com/ricemath/ricemath-cgt/blob/main/PROVENANCE.md) for details.

## Release notes

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cgt/blob/main/CHANGELOG.md).

### Unreleased

- Eleven more functions are in their modules, not at the crate root: `nim_discrete_log`, `nim_is_primitive`, `nim_product_128`, `nim_square_128`, `nim_power_128`, `nim_inverse_128`, `staircase_nim_winning_move`, `lasker_nim_grundy`, `lasker_nim_is_p_position`, `hex_grundy` and `green_graph_value`. The library has 37 functions in all.
- This page states a limit of `thermograph`: a game that hides a number, such as `{-5 | 5}`, gives `NoValue`.

### 0.1.1 (2026-12-08)

- Rust crate `ricemath-cgt` on crates.io. Python package `pyrmathcgt` (0.1.1, 2026-12-11) and JavaScript package `@ricemath/cgt` (0.1.1, 2026-12-12) have the same functions.

### 0.1.0 (2026-12-07)

- First release of the Rust crate `ricemath-cgt` on crates.io. Every result is exact. The library has no dependency.
- All 26 functions are available at the crate root. The crate also works without `std`.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cgt/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
