# ricemath_cgt, for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cgt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cgt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cgt/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cgt/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cgt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-cgt/blob/main/cobol/README.md)

`ricemath-cgt` is a library of exact answers for two-player games with no luck. In these games, two players take turns, and the player who cannot move loses. The library gives you whole numbers and fractions, never rounded numbers. You can find the winning move in nim, the Grundy values of subtraction games and octal games, the value of a Hackenbush picture, the simplest surreal number in a range, and the losing positions of Wythoff's game.

This page is for the Ada package `ricemath_cgt` (version 0.1.1). It is a native Ada 2022 port. It has no C library and no Rust code behind it. It has the same functions as the Rust crate, with one exception: the thermograph functions are not in the Ada package yet.

## Install

The package `ricemath_cgt` is not in the Alire index yet, so `alr with ricemath_cgt` alone does not work today.
Use a copy of this repository:

```sh
git clone https://github.com/ricemath/ricemath-cgt
```

Then use one of these two ways.

With Alire, add the crate from the copy. The crate name is the name in `ada/alire.toml`. Replace `<path of the copy>` with the path of your copy:

```sh
alr with ricemath_cgt --use=<path of the copy>/ada
```

With `gprbuild`, add the project file to your own project file:

```ada
with "ricemath-cgt/ada/ricemath_cgt.gpr";
```

- **Supported versions:** GNAT with Ada 2022 support (GNAT 13 or later). The package is built with `-gnat2022`.
- **Supported platforms:** each platform that has GNAT. The package has no C code and no system call.
- **Tests:** the AUnit tests are in `ada/tests`. Use `gprbuild -P ada/tests/ricemath_cgt_tests.gpr` from the root of the clone, then run `target/ada/lib/tests/run_tests`.

## Quick start

The root package is `Ricemath_Cgt`. Each group of functions has a child package, for example `Ricemath_Cgt.Nim`. This program uses three functions and shows one error. The error is a value: you read it, and nothing is raised.

<!-- example-code -->
```ada
with Ada.Characters.Latin_1;
with Interfaces;
with Ricemath_Cgt;
with Ricemath_Cgt.Nim;
with Ricemath_Cgt.Nimpos;
with Ricemath_Cgt.Wythoff;

package body Cgt_Example is
   use Interfaces;
   use Ricemath_Cgt;

   LF : constant Character := Ada.Characters.Latin_1.LF;

   function Img (N : Unsigned_64) return String is
      S : constant String := N'Image;
   begin
      return S (S'First + 1 .. S'Last);
   end Img;

   function Report return String is
      Product : constant Nim.Nimber := Nim.Nim_Product (3, 7);
      Heaps   : constant Nimpos.Heap_Array := (3, 5, 7);
      Move    : constant Nimpos.Move := Nimpos.Nim_Winning_Move (Heaps);
      Pair    : constant Wythoff.Pair_Result := Wythoff.Wythoff_Pair (5);
      Inverse : constant Nim.Nimber_Result := Nim.Nim_Inverse (0);
   begin
      return
        "nim_product (3, 7) = " & Img (Product) & LF
        & "nim_winning_move: heap " & Img (Unsigned_64 (Move.Index))
        & " to " & Img (Move.Count) & LF
        & "wythoff_pair (5) = (" & Img (Pair.A) & ", " & Img (Pair.B) & ")"
        & LF
        & "nim_inverse (0): "
        & Display (Nim.To_Error (Inverse.Why)) & LF;
   end Report;
end Cgt_Example;
```

This is the file `ada/examples/cgt_example.adb`. The program `ada/examples/cgt_example_main.adb` prints the report. It gives this output:

<!-- example-output -->
```text
nim_product (3, 7) = 14
nim_winning_move: heap 0 to 2
wythoff_pair (5) = (8, 13)
nim_inverse (0): invalid input a: the nimber 0 has no inverse
```

A test in `ada/tests/example_tests.adb` runs the example. It fails and names the line of this page when the code or the output here is not the same as the real one.

## Functions

Heap sizes and removals count tokens. Nimbers and game values have no unit. Indices start at 0. A `Nimber` is `Interfaces.Unsigned_64`. A `Dyadic` is a fraction `Num / 2**Exp` with `Num` a `Long_Long_Integer` and `Exp` from 0 to 62. A call that can fail gives a result record with a `Why` field. `Why = None` (or `Okay`) means success. Any other value gives an `Error` through `To_Error`, and `Display` gives its text.

### Nim_Product (nim_product)

**In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.

**Ada call:** `function Nim_Product (A, B : Nimber) return Nimber` in the package `Ricemath_Cgt.Nim`.

**Inputs and units:** `A` and `B`: nimbers, whole numbers from 0 to 2^64 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

**Example:**

```ada
Product : constant Nim.Nimber := Nim.Nim_Product (3, 7);
```

### Nim_Square (nim_square)

**In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.

**Ada call:** `function Nim_Square (A : Nimber) return Nimber` in the package `Ricemath_Cgt.Nim`.

**Inputs and units:** `A`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

**Example:**

```ada
Square : constant Nim.Nimber := Nim.Nim_Square (5);
```

### Nim_Power (nim_power)

**In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.

**Ada call:** `function Nim_Power (A, E : Nimber) return Nimber` in the package `Ricemath_Cgt.Nim`.

**Inputs and units:** `A`: a nimber from 0 to 2^64 - 1. `E`: the exponent, a whole number from 0 to 2^64 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1, also when `A` is 0.

**It fails when:** it never fails.

**Example:**

```ada
Power : constant Nim.Nimber := Nim.Nim_Power (2, 10);
One   : constant Nim.Nimber := Nim.Nim_Power (0, 0);  --  1
```

### Nim_Inverse (nim_inverse)

**In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.

**Ada call:** `function Nim_Inverse (A : Nimber) return Nimber_Result` in the package `Ricemath_Cgt.Nim`. The result has the discriminant `Why` and, when `Why = None`, the field `Value`.

**Inputs and units:** `A`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the nimber `x` with `a` times `x` equal to 1.

**It fails when:** `a` is 0. `Why` is `Zero_Inverse`, and `To_Error` gives `InvalidInput` for `a`.

**Example:**

```ada
Inverse : constant Nim.Nimber_Result := Nim.Nim_Inverse (6);
--  Inverse.Why = Nim.None, and Nim.Nim_Product (6, Inverse.Value) = 1
```

### Nim_Sqrt (nim_sqrt)

**In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.

**Ada call:** `function Nim_Sqrt (A : Nimber) return Nimber` in the package `Ricemath_Cgt.Nimfield`.

**Inputs and units:** `A`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nimber whose nim square is `a`.

**It fails when:** it never fails.

**Example:**

```ada
Root : constant Nimfield.Nimber := Nimfield.Nim_Sqrt (9);
--  Nim.Nim_Square (Root) = 9
```

### Nim_Trace (nim_trace)

**In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.

**Ada call:** `function Nim_Trace (A : Nimber) return Nimber` in the package `Ricemath_Cgt.Nimfield`.

**Inputs and units:** `A`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** 0 or 1, as a whole number.

**It fails when:** it never fails.

**Example:**

```ada
Bit : constant Nimfield.Nimber := Nimfield.Nim_Trace (9);  --  0 or 1
```

### Nim_Order (nim_order)

**In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.

**Ada call:** `function Nim_Order (A : Nimber) return Nim.Nimber_Result` in the package `Ricemath_Cgt.Nimfield`.

**Inputs and units:** `A`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the smallest exponent `e` above 0 with `a` to the power `e` equal to 1.

**It fails when:** `a` is 0. `Why` is `Zero_Order`, and `To_Error` gives `InvalidInput` for `a`.

**Example:**

```ada
Order : constant Nim.Nimber_Result := Nimfield.Nim_Order (1);
--  Order.Value = 1
```

### Nim_Discrete_Log (nim_discrete_log)

**In plain words:** Finds the smallest exponent `e` with `base` to the power `e` equal to `a`. Use it to undo a nim power.

**Ada call:** `function Nim_Discrete_Log (Base, A : Nimber) return Nim.Nimber_Result` in the package `Ricemath_Cgt.Nimfield`.

**Inputs and units:** `Base` and `A`: nimbers from 0 to 2^64 - 1. They have no unit.

**Result:** the least exponent, a whole number.

**It fails when:** `Base` is 0 (`Zero_Base`, `InvalidInput` for `base`), `A` is 0 (`Zero_Target`, `InvalidInput` for `a`), `A` is not a power of `Base` (`Outside_Subgroup`, `NoValue`), or the exponent does not fit 64 bits (`Exceeds_U64`, `NoValue`).

**Example:**

```ada
Log : constant Nim.Nimber_Result := Nimfield.Nim_Discrete_Log (2, 1);
--  Log.Value = 0
```

### Nim_Is_Primitive (nim_is_primitive)

**In plain words:** Tells you if a nimber has the largest possible order, 2^64 - 1. Use it to find generators of the nimber field.

**Ada call:** `function Nim_Is_Primitive (A : Nimber) return Boolean` in the package `Ricemath_Cgt.Nimfield`.

**Inputs and units:** `A`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** true when the order of `A` is 2^64 - 1. The nimber 0 gives false.

**It fails when:** it never fails.

**Example:**

```ada
Yes : constant Boolean := Nimfield.Nim_Is_Primitive (1);  --  False
```

### Nim_Product_128 (nim_product_128)

**In plain words:** Multiplies two nimbers below 2^128 by the nimber rules.

**Ada call:** `function Nim_Product_128 (A, B : Nimber_128) return Nimber_128` in the package `Ricemath_Cgt.Nimfield`. `Nimber_128` is `Interfaces.Unsigned_128`.

**Inputs and units:** `A` and `B`: nimbers from 0 to 2^128 - 1. They have no unit.

**Result:** the nim product, from 0 to 2^128 - 1.

**It fails when:** it never fails.

**Example:**

```ada
Product : constant Nimfield.Nimber_128 := Nimfield.Nim_Product_128 (3, 7);
```

### Nim_Square_128 (nim_square_128)

**In plain words:** Gives the nim product of a nimber below 2^128 with itself.

**Ada call:** `function Nim_Square_128 (A : Nimber_128) return Nimber_128` in the package `Ricemath_Cgt.Nimfield`.

**Inputs and units:** `A`: a nimber from 0 to 2^128 - 1. It has no unit.

**Result:** the nim square, from 0 to 2^128 - 1.

**It fails when:** it never fails.

**Example:**

```ada
Square : constant Nimfield.Nimber_128 := Nimfield.Nim_Square_128 (5);
```

### Nim_Power_128 (nim_power_128)

**In plain words:** Multiplies a nimber below 2^128 by itself `e` times. An exponent of 0 gives 1, also for the nimber 0.

**Ada call:** `function Nim_Power_128 (A, E : Nimber_128) return Nimber_128` in the package `Ricemath_Cgt.Nimfield`.

**Inputs and units:** `A`: a nimber from 0 to 2^128 - 1. `E`: the exponent, from 0 to 2^128 - 1. Neither has a unit.

**Result:** the nim power, from 0 to 2^128 - 1.

**It fails when:** it never fails.

**Example:**

```ada
Power : constant Nimfield.Nimber_128 := Nimfield.Nim_Power_128 (2, 10);
```

### Nim_Inverse_128 (nim_inverse_128)

**In plain words:** Finds the nimber below 2^128 that gives 1 when you multiply it with `a`.

**Ada call:** `function Nim_Inverse_128 (A : Nimber_128) return Nimber_128_Result` in the package `Ricemath_Cgt.Nimfield`.

**Inputs and units:** `A`: a nimber from 1 to 2^128 - 1. It has no unit.

**Result:** the nimber `x` with `a` times `x` equal to 1.

**It fails when:** `A` is 0. `Why` is `Zero_Inverse`, and `To_Error` gives `InvalidInput` for `a`.

**Example:**

```ada
Inverse : constant Nimfield.Nimber_128_Result := Nimfield.Nim_Inverse_128 (6);
```

### Nim_Winning_Move (nim_winning_move)

**In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.

**Ada call:** `function Nim_Winning_Move (Heaps : Heap_Array) return Move` in the package `Ricemath_Cgt.Nimpos`. `Heap_Array` is an array of `Interfaces.Unsigned_64`. `Move` has the field `Found`, and when it is true, `Index` and `Count`.

**Inputs and units:** `Heaps`: a list of heap sizes in tokens. Each size is from 0 to 2^64 - 1. The list can have any length.

**Result:** the heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take. `Count` is the new size.

**It fails when:** it never fails.

**Example:**

```ada
Heaps : constant Nimpos.Heap_Array := (3, 5, 7);
Move  : constant Nimpos.Move := Nimpos.Nim_Winning_Move (Heaps);
```

### Misere_Nim_Is_P_Position (misere_nim_is_p_position)

**In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.

**Ada call:** `function Misere_Nim_Is_P_Position (Heaps : Heap_Array) return Boolean` in the package `Ricemath_Cgt.Nimpos`.

**Inputs and units:** `Heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses, and false if not. An empty list gives false.

**It fails when:** it never fails.

**Example:**

```ada
Heaps : constant Nimpos.Heap_Array := (1, 1);
Lost  : constant Boolean := Nimpos.Misere_Nim_Is_P_Position (Heaps);
```

### Moore_Nim_Is_P_Position (moore_nim_is_p_position)

**In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.

**Ada call:** `function Moore_Nim_Is_P_Position (Heaps : Heap_Array; K : Interfaces.Unsigned_32) return Bool_Result` in the package `Ricemath_Cgt.Nimpos`. `Bool_Result` has the field `Ok` and, when it is true, `Value`.

**Inputs and units:** `Heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. `K`: how many heaps one move may touch, from 1 to 2^32 - 1.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** `k` is 0. `Ok` is false. The constant `K_Error` is the error: `InvalidInput` for `k`.

**Example:**

```ada
Heaps : constant Nimpos.Heap_Array := (1, 2, 3);
Lost  : constant Nimpos.Bool_Result := Nimpos.Moore_Nim_Is_P_Position (Heaps, 2);
```

### Subtraction_Grundy (subtraction_grundy)

**In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.

**Ada call:** `procedure Subtraction_Grundy (Set : Set_Array; Output : in out Grundy_Array; Why : out Reason)` in the package `Ricemath_Cgt.Subtraction`.

**Inputs and units:** `Set`: the allowed numbers of tokens to remove, an array of `Interfaces.Unsigned_32`. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. `Output`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `Output` is filled. Each value is at most the length of `Set`.

**It fails when:** `Set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`Bad_Set` or `Empty_Set`, `InvalidInput` for `set`). It also fails with `Overflow` (`NoValue`) when a value does not fit.

**Example:**

```ada
Set    : constant Subtraction.Set_Array := (1, 3, 4);
Output : Subtraction.Grundy_Array (0 .. 7);
Why    : Subtraction.Reason;
...
Subtraction.Subtraction_Grundy (Set, Output, Why);
```

### Subtraction_Period (subtraction_period)

**In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.

**Ada call:** `procedure Subtraction_Period (Set : Set_Array; Result : out Period_Result)` in the package `Ricemath_Cgt.Subtraction`. `Period_Result` has the discriminant `Why` and the fields `Mu` and `Lambda`.

**Inputs and units:** `Set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64.

**Result:** two whole numbers: where the repeat starts (`Mu`) and the length of the repeat (`Lambda`), both counted in heap sizes.

**It fails when:** `Set` is not valid (`Bad_Set` or `Empty_Set`, `InvalidInput` for `set`). It fails with `Budget` (`NoValue`) when the search takes more than 2^24 steps.

**Example:**

```ada
Set    : constant Subtraction.Set_Array := (1, 3, 4);
Result : Subtraction.Period_Result;
...
Subtraction.Subtraction_Period (Set, Result);
```

### Octal_Grundy (octal_grundy)

**In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.

**Ada call:** `procedure Octal_Grundy (Code : String; Values : in out Value_Array; Result : out Game_Result)` in the package `Ricemath_Cgt.Octal`.

**Inputs and units:** `Code`: text that starts with `0.`, then 1 to 32 digits from 0 to 7. The last digit is not 0. `Values`: a list of `Interfaces.Unsigned_32` to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `Values` is filled.

**It fails when:** the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`Prefix`, `Bad_Octal`; `InvalidInput` for `code`). It fails with `NoValue` (`Overflow` or `Mex`) when a value reaches 8192.

**Example:**

```ada
Values : Octal.Value_Array (0 .. 9);
Result : Octal.Game_Result;
...
Octal.Octal_Grundy ("0.77", Values, Result);
```

### Octal_Period (octal_period)

**In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.

**Ada call:** `procedure Octal_Period (Code : String; Values : in out Value_Array; Result : out Game_Result)` in the package `Ricemath_Cgt.Octal`. `Game_Result` has the fields `Found`, `Start` and `Period`.

**Inputs and units:** `Code`: the same text as for `Octal_Grundy`. `Values`: a list to fill. A longer list gives more proof.

**Result:** the start and the length of the repeat, or nothing (`Found` is false) when the list is too short to prove a repeat. Nothing does not prove that no repeat exists.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).

**Example:**

```ada
Values : Octal.Value_Array (0 .. 99);
Result : Octal.Game_Result;
...
Octal.Octal_Period ("0.77", Values, Result);
```

### Hex_Grundy (hex_grundy)

**In plain words:** Fills in the Grundy values of a hexadecimal game, for heap sizes 0 and up. The code starts with the first digit `0`, `4`, `8` or `c`, then a dot, then 1 to 32 hexadecimal digits. The last digit is not `0`, except the code `d0.0` when `d0` is not `0`. Bit 8 of a digit lets a heap split in three.

**Ada call:** `procedure Hex_Grundy (Code : String; Values : in out Value_Array; Result : out Game_Result)` in the package `Ricemath_Cgt.Octal`. The same `Value_Array` and `Game_Result` as `Octal_Grundy`.

**It fails when:** the code does not have a valid first digit and dot, has a wrong number of digits, has a wrong digit, or ends in 0 (`Hex_Prefix`, `Bad_Hex`; `InvalidInput` for `code`). It fails with `NoValue` (`Overflow` or `Mex`) when a value reaches 8192.

**Example:**

```ada
Values : Octal.Value_Array (0 .. 2);
Result : Octal.Game_Result;
...
Octal.Hex_Grundy ("4.0", Values, Result);
--  Values = (0, 0, 1)
```

**Other names:** the Rust function `octal::hex_grundy`; the C function `rm_cgt_hex_grundy` is this function.


### Birthday (birthday)

**In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.

**Ada call:** `function Birthday (X : Dyadic) return Interfaces.Unsigned_64` in the package `Ricemath_Cgt.Surreal`.

**Inputs and units:** `X`: a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62.

**Result:** the birthday, a whole number of days. Zero has birthday 0.

**It fails when:** it never fails.

**Example:**

```ada
Days : constant Interfaces.Unsigned_64 := Surreal.Birthday ((Num => 3, Exp => 2));
```

### Simplest_Between (simplest_between)

**In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.

**Ada call:** `procedure Simplest_Between (Lo, Hi : Option; Result : out Dyadic; Why : out Reason)` in the package `Ricemath_Cgt.Surreal`. `Option` is `Dyadic_Ops.Option`: `Present` is false for no bound.

**Inputs and units:** `Lo` and `Hi`: dyadic rationals, or nothing for no bound. If both exist, `Lo` is below `Hi`.

**Result:** the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0.

**It fails when:** both bounds exist and `Lo` is not below `Hi` (`Hi_Not_Above`, `InvalidInput` for `hi`). It fails with `Overflow` (`NoValue`) when the answer does not fit a dyadic rational.

**Example:**

```ada
Result : Dyadic;
Why    : Surreal.Reason;
...
Surreal.Simplest_Between
  (Lo => (Present => False), Hi => (Present => False),
   Result => Result, Why => Why);  --  Result = 0
```

### Sign_Expansion (sign_expansion)

**In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.

**Ada call:** `procedure Sign_Expansion (X : Dyadic; Output : in out Sign_Array; Len : out Natural; Why : out Reason)` in the package `Ricemath_Cgt.Surreal`.

**Inputs and units:** `X`: a dyadic rational. `Output`: a list of signs (`Interfaces.Integer_8`) to fill. It needs at least `Birthday (X)` places.

**Result:** the count of signs written, in `Len`. The signs are +1 or -1.

**It fails when:** `Output` is too short (`Out_Short`, `InvalidInput` for `out`). Nothing is written then.

**Example:**

```ada
Signs : Surreal.Sign_Array (0 .. 7);
Len   : Natural;
Why   : Surreal.Reason;
...
Surreal.Sign_Expansion ((Num => 3, Exp => 2), Signs, Len, Why);
```

### From_Sign_Expansion (from_sign_expansion)

**In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.

**Ada call:** `procedure From_Sign_Expansion (Signs : Sign_Array; Result : out Dyadic; Why : out Reason)` in the package `Ricemath_Cgt.Surreal`.

**Inputs and units:** `Signs`: a list of +1 and -1 values. It can have any length. An empty list means 0.

**Result:** the dyadic rational at the end of the path.

**It fails when:** an entry is not +1 or -1 (`Signs_Bad`, `InvalidInput` for `signs`). It fails with `Overflow` (`NoValue`) when the result does not fit a dyadic rational.

**Example:**

```ada
Signs  : constant Surreal.Sign_Array := (1, 1, -1);
Result : Dyadic;
Why    : Surreal.Reason;
...
Surreal.From_Sign_Expansion (Signs, Result, Why);
```

### Canonical_Options (canonical_options)

**In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.

**Ada call:** `function Canonical_Options (X : Dyadic) return Options` in the package `Ricemath_Cgt.Surreal`. `Options` has the fields `Left` and `Right`, each an `Option`.

**Inputs and units:** `X`: a dyadic rational.

**Result:** a pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero.

**It fails when:** it never fails.

**Example:**

```ada
Pair : constant Surreal.Options := Surreal.Canonical_Options ((Num => 3, Exp => 2));
```

### Blue_Red_String_Value (blue_red_string_value)

**In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.

**Ada call:** `function Blue_Red_String_Value (Blue : Bool_Array) return Dyadic_Result` in the package `Ricemath_Cgt.Hackenbush`. `Dyadic_Result` has the discriminant `Why` and, when `Why = None`, the field `Value`.

**Inputs and units:** `Blue`: a list of true or false values, from the ground up. True is a blue edge. False is a red edge. The list can be empty.

**Result:** the exact value, a dyadic rational. An empty list gives 0.

**It fails when:** the value does not fit a dyadic rational (`Overflow`, `NoValue`).

**Example:**

```ada
Stalk : constant Hackenbush.Bool_Array := (True, False, True);
Value : constant Hackenbush.Dyadic_Result := Hackenbush.Blue_Red_String_Value (Stalk);
```

### Green_Tree_Value (green_tree_value)

**In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.

**Ada call:** `function Green_Tree_Value (Parent : Parent_Array) return Nimber_Result` in the package `Ricemath_Cgt.Hackenbush`.

**Inputs and units:** `Parent`: a list with one entry for each edge, of `Interfaces.Unsigned_32`. Vertex 0 is the ground. Entry `Parent'First + i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges.

**Result:** the nimber of the tree. An empty list gives 0.

**It fails when:** a parent index is not below its vertex, or there are more than 256 edges (`Bad_Parent` or `Too_Many_Edges`, `InvalidInput` for `parent`). It fails with `Overflow` (`NoValue`) when a value does not fit.

**Example:**

```ada
Parents : constant Hackenbush.Parent_Array := (0, 0, 1);
Value   : constant Hackenbush.Nimber_Result := Hackenbush.Green_Tree_Value (Parents);
```

### Green_Graph_Value (green_graph_value)

**In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.

**Ada call:** `function Green_Graph_Value (Edges : Edge_Array) return Nimber_Result` in the package `Ricemath_Cgt.Hackenbush`. An `Edge` has the fields `U` and `V`.

**Inputs and units:** `Edges`: a list of pairs of vertex labels, from 0 to 256. Label 0 is the ground. There are at most 256 edges.

**Result:** the nimber of the drawing. An empty list gives 0.

**It fails when:** there are more than 256 edges or a label is above 256 (`Bad_Edges`, `InvalidInput` for `edges`). It fails with `Overflow` (`NoValue`) on overflow.

**Example:**

```ada
Edges : constant Hackenbush.Edge_Array := ((0, 1), (1, 2), (2, 0));
Value : constant Hackenbush.Nimber_Result := Hackenbush.Green_Graph_Value (Edges);
```

### Wythoff_Pair (wythoff_pair)

**In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.

**Ada call:** `function Wythoff_Pair (K : Heap) return Pair_Result` in the package `Ricemath_Cgt.Wythoff`. `Heap` is `Interfaces.Unsigned_64`. `Pair_Result` has the discriminant `Ok` and, when it is true, the fields `A` and `B`.

**Inputs and units:** `K`: the index of the pair, from 0 to 2^64 - 1. It has no unit.

**Result:** two heap sizes in tokens, the smaller first. The index 0 gives (0, 0).

**It fails when:** the larger heap does not fit in 64 bits (`Ok` is false; `Pair_Error` gives the `NoValue` error).

**Example:**

```ada
Pair : constant Wythoff.Pair_Result := Wythoff.Wythoff_Pair (2);  --  (3, 5)
```

### Is_Wythoff_P_Position (is_wythoff_p_position)

**In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.

**Ada call:** `function Is_Wythoff_P_Position (A, B : Heap) return Boolean` in the package `Ricemath_Cgt.Wythoff`.

**Inputs and units:** `A` and `B`: the two heap sizes in tokens, each from 0 to 2^64 - 1. The order does not matter.

**Result:** true when the player to move loses. The position (0, 0) gives true.

**It fails when:** it never fails.

**Example:**

```ada
Lost : constant Boolean := Wythoff.Is_Wythoff_P_Position (3, 5);  --  True
```

### Wythoff_Winning_Move (wythoff_winning_move)

**In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.

**Ada call:** `function Wythoff_Winning_Move (A, B : Heap) return Move_Result` in the package `Ricemath_Cgt.Wythoff`. `Move_Result` has the discriminant `Found` and, when it is true, the fields `A` and `B`.

**Inputs and units:** `A` and `B`: the two heap sizes in tokens, each from 0 to 2^64 - 1.

**Result:** the new heap sizes, in the same order as the input. The result is nothing (`Found` is false) when the position is already losing.

**It fails when:** it never fails.

**Example:**

```ada
Move : constant Wythoff.Move_Result := Wythoff.Wythoff_Winning_Move (4, 9);
```

Not in this language: thermograph, thermograph_of_number. The Ada package has no thermograph type yet. Use the Rust crate or the Go package for thermographs.

## Errors

The library never raises an exception for bad input. A call that can fail tells you with a `Why` value or with the field `Ok` or `Found`. Use `To_Error` of the child package to get an `Error`. An `Error` has a `Kind`: `Invalid_Input` (a wrong argument, with its `Name` and `Reason`) or `No_Value` (the answer does not exist or does not fit). `Display (E)` gives the same text as the Rust crate, and `Identifier (E)` gives a short name.

An error case:

```text
nim_inverse (0): invalid input a: the nimber 0 has no inverse
```

## Number types

- A nimber is `Interfaces.Unsigned_64`. The 128-bit functions use `Interfaces.Unsigned_128`.
- A dyadic rational is the record `Dyadic` with `Num` (`Long_Long_Integer`) and `Exp` (0 to 62).
- Counts of tokens are `Interfaces.Unsigned_64`.
- No result is a floating point number.

## Accuracy

All results are exact. The tests compare each function with the Rust crate on many inputs. Part of the package is proved free of run-time errors with GNATprove.

## Release notes

- 0.1.1: first Ada release. It has every public function of the Rust crate, except the thermograph functions.

## Help

Report a fault in the [issue tracker](https://github.com/ricemath/ricemath-cgt/issues). More pages and the home of the library are at https://ricemath.com/cgt.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
