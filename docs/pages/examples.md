# Worked examples

These examples show three tasks from daily work, each with a different group of functions.

## Choose the first move in a pile game with three piles

A game has three piles of 3, 4 and 5 tokens. A move takes any number of tokens from one pile. The player who takes the last token wins. The function returns the pile index (0 is the first pile) and the tokens left in it after the winning move.

```rust
use ricemath_cgt::nim_winning_move;

fn main() {
    let winning_move = nim_winning_move(&[3, 4, 5]);
    println!("winning move (heap index, tokens left): {winning_move:?}");
}
```

```python
import pyrmathcgt as cgt

move = cgt.nim_winning_move([3, 4, 5])
print(f"winning move (heap index, tokens left): {move}")
```

```text
winning move (heap index, tokens left): Some((0, 1))
```

The result means that you take 2 tokens from the first pile, which leaves 1 token. After that move, the other player is in a losing position.

## Multiply two nimbers and find the inverse of one

A nimber is a whole number that stands for a game value. Nimbers use their own product, which is not the usual product. The example uses the nimbers 2 and 3. The inverse of 2 is the nimber that gives 1 when it is multiplied by 2.

```rust
use ricemath_cgt::{nim_inverse, nim_product};

fn main() {
    let (a, b) = (2_u64, 3_u64);
    let inverse = nim_inverse(a).unwrap();
    println!("{a} x {b} = {}, 1/{a} = {inverse}", nim_product(a, b));
}
```

```python
import pyrmathcgt as cgt

a, b = 2, 3
inverse = cgt.nim_inverse(a)
print(f"{a} x {b} = {cgt.nim_product(a, b)}, 1/{a} = {inverse}")
```

```text
2 x 3 = 1, 1/2 = 3
```

The result means that 2 times 3 is 1 in the nimber product. A nimber game with value 2 is cancelled by a game with value 3.

## Find the repeat length of a subtraction game with moves 1, 2 and 3

A subtraction game removes a number of tokens from one pile. The allowed numbers are 1, 2 and 3. The function gives the value of each pile size from 0 to 7. It also gives the preperiod (the length of the start before the pattern repeats) and the period (the length of the pattern).

```rust
use ricemath_cgt::{subtraction_grundy, subtraction_period};

fn main() {
    let set = [1_u32, 2, 3];
    let mut out = [0_u32; 8];
    subtraction_grundy(&set, &mut out).unwrap();
    let (preperiod, period) = subtraction_period(&set).unwrap();
    println!("G(0..8) = {out:?}");
    println!("preperiod = {preperiod}, period = {period}");
}
```

```python
import pyrmathcgt as cgt

out = [0] * 8
cgt.subtraction_grundy([1, 2, 3], out)
preperiod, period = cgt.subtraction_period([1, 2, 3])
print(f"G(0..8) = {out}")
print(f"preperiod = {preperiod}, period = {period}")
```

```text
G(0..8) = [0, 1, 2, 3, 0, 1, 2, 3]
preperiod = 0, period = 4
```

The result means that the pattern repeats every 4 pile sizes. A pile of 4, 8 or 12 tokens has value 0, so the player to move loses.
