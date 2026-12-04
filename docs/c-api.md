# C library

`capi/` is a thin C99 layer over 36 Rust functions, with the same exact results.
It builds static and shared libraries, allocates nothing, and is not published.
There are no `_f32` functions: computation uses integers, nimbers and dyadic
rationals. `unsafe` is confined to the C boundary; the core forbids it.
`thermograph(left: &[Thermograph], right: &[Thermograph])` is skipped for
CGT-C-EXPORT-1-THERMOGRAPH: the core type has private fields and no public
constructor from wall data. The existing `rm_cgt_thermograph` struct is an
output mirror, not a core input type; its C layout cannot be reinterpreted as
the Rust type. Exporting this function requires a public core constructor
before the C layer can validate and convert option arrays and call the core.
Changing the core is outside this row. `thermograph_of_number` remains available,
and fixture rows for `thermograph` remain counted as skipped by the C replay.

## Build and link

Run from the repository root:

```sh
cargo build --release -p ricemath-cgt-capi
python3 -I tools/gen_capi.py
```

The second command generates `capi/include/ricemath_cgt.h`. Include
`"ricemath_cgt.h"` in your program. On Linux, link statically with:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_cgt_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its search path when running:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_cgt_capi -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a `no_std` firmware target, the gate builds only the static library:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-cgt-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

Install that Rust target before building. Link only one Rust static library into
a firmware image. With `std`, a caught panic returns `RM_CGT_PANIC`. The bare-metal
`no_std` build has no unwinding; its panic handler loops.

## Arguments and outputs

Arguments follow the Rust function's order, then the outputs. Every computing
function returns an `int32_t` status and takes a final `rm_cgt_error_detail *detail`;
`NULL` is allowed for this detail pointer. The three query functions below have
no detail argument. A slice becomes a pointer and a `size_t` element count.
An optional bound becomes an `int32_t` flag (0 or 1) and a dyadic pointer.
That pointer must be nonnull even when the flag is 0.

All other pointers must be nonnull, including arrays of length 0. They must be
aligned and valid for the requested access and length (at most `isize::MAX`
bytes). An output must not overlap any other argument. These validity and
overlap requirements are the caller's responsibility; only null is checked.
The `code` string is zero-terminated UTF-8. `blue` contains bytes 0 (Red/Right)
and 1 (Blue/Left), ordered from the ground upward. Signs are `int8_t` +1 or -1.

Scalar and struct outputs are written only on success. An output array may hold
partial values after `RM_CGT_NO_VALUE`. A missing optional result is successful:
its flag is 0 and its other fields are zero. Boolean results are 0 or 1.
The output length selects the Grundy prefix, starting at heap size 0.
The limits and validation rules of the [Rust API](../README.md) apply here too.

The following table gives the complete C parameter order except for the final
`rm_cgt_error_detail *detail` shared by every row. Every function name has the
prefix `rm_cgt_`. Types `D`, `Pair`, `Move`, `Period`, `Options` and `Graph` in the
table mean the corresponding `rm_cgt_` structs described below.
Results and temperatures are dimensionless unless another unit is shown.

| Function | C parameters before `detail` | Result and unit |
|---|---|---|
| `nim_product` | `uint64_t a, uint64_t b, uint64_t *out` | Product nimber |
| `nim_square` | `uint64_t a, uint64_t *out` | Square nimber |
| `nim_power` | `uint64_t a, uint64_t e, uint64_t *out` | Power nimber; `e` counts powers |
| `nim_inverse` | `uint64_t a, uint64_t *out` | Inverse nimber |
| `nim_sqrt` | `uint64_t a, uint64_t *out` | Square-root nimber |
| `nim_trace` | `uint64_t a, uint64_t *out` | GF(2) value, 0 or 1 |
| `nim_order` | `uint64_t a, uint64_t *out` | Multiplicative order, exponent count |
| `wythoff_pair` | `uint64_t k, Pair *out` | Pair indexed by `k`, tokens per heap |
| `is_wythoff_p_position` | `uint64_t a, uint64_t b, int32_t *out` | P-position flag; inputs count tokens |
| `wythoff_winning_move` | `uint64_t a, uint64_t b, Pair *out` | Optional remaining tokens per heap |
| `birthday` | `const D *x, uint64_t *out` | Birthday in days |
| `nim_winning_move` | `const uint64_t *heaps, size_t heaps_len, Move *out` | Optional heap index and remaining tokens |
| `misere_nim_is_p_position` | `const uint64_t *heaps, size_t heaps_len, int32_t *out` | P-position flag; heaps count tokens |
| `moore_nim_is_p_position` | `const uint64_t *heaps, size_t heaps_len, uint32_t k, int32_t *out` | P-position flag; `k` counts heaps |
| `subtraction_grundy` | `const uint32_t *set, size_t set_len, uint32_t *out, size_t out_len` | Grundy nimbers; `set` counts tokens |
| `subtraction_period` | `const uint32_t *set, size_t set_len, Period *out` | Start and period in heap sizes |
| `octal_grundy` | `const char *code, uint32_t *out, size_t out_len` | Grundy nimbers by heap size |
| `octal_period` | `const char *code, uint32_t *out, size_t out_len, Period *period` | Grundy nimbers and optional certified period |
| `blue_red_string_value` | `const uint8_t *blue, size_t blue_len, D *out` | Dyadic game value |
| `green_tree_value` | `const uint32_t *parent, size_t parent_len, uint64_t *out` | Tree nimber; parent entries are vertex indices |
| `simplest_between` | `int32_t has_lo, const D *lo, int32_t has_hi, const D *hi, D *out` | Simplest dyadic strictly between bounds |
| `sign_expansion` | `const D *x, int8_t *out, size_t out_len, size_t *len` | Signs and written sign count |
| `from_sign_expansion` | `const int8_t *signs, size_t signs_len, D *out` | Dyadic value |
| `canonical_options` | `const D *x, Options *out` | Optional left and right dyadics |
| `thermograph_of_number` | `const D *x, Graph *out` | Mast, temperature and walls |
| `green_graph_value` | `const uint32_t *edges, size_t edges_len, uint64_t *out` | Graph nimber; flat endpoint pairs |
| `staircase_nim_winning_move` | `const uint64_t *coins, size_t coins_len, Move *out` | Optional step index and coins moved |
| `lasker_nim_grundy` | `uint64_t n, uint64_t *out` | Heap Grundy nimber; saturates at `UINT64_MAX` |
| `lasker_nim_is_p_position` | `const uint64_t *heaps, size_t heaps_len, int32_t *out` | Exact P-position flag |
| `hex_grundy` | `const char *code, uint32_t *out, size_t out_len` | Hexadecimal-game Grundy prefix |

Lengths and indices count elements and are zero-based where they identify an
entry. Graph `edges_len` counts endpoints, must be even and at most 512;
labels are at most 256, with vertex 0 as ground. Loops and parallel edges
are allowed; floating components contribute nothing.
`parent[i - 1]` is the parent of vertex `i`, with ground vertex 0.

## Structs

Use the generated declarations rather than duplicating ABI layouts:

| C struct (table shorthand) | Fields in declaration order | Meaning |
|---|---|---|
| `rm_cgt_dyadic` (`D`) | `int64_t num; uint32_t exp;` | `num / 2^exp`; results in lowest terms, `exp <= 62` |
| `rm_cgt_pair` (`Pair`) | `int32_t found; uint64_t a, b;` | Pair present when `found == 1` |
| `rm_cgt_nim_move` (`Move`) | `int32_t found; size_t heap; uint64_t size;` | Move present, heap index, tokens left |
| `rm_cgt_period` (`Period`) | `int32_t found; size_t start, period;` | Period present, first periodic heap size, length |
| `rm_cgt_options` (`Options`) | `int32_t has_left, has_right; rm_cgt_dyadic left, right;` | Independent presence flags and values |
| `rm_cgt_thermograph` (`Graph`) | `rm_cgt_dyadic mast, temperature; size_t left_len, right_len; rm_cgt_dyadic left[32][2], right[32][2];` | Each wall entry is `[temperature, value]`; unused entries are zero |
| `rm_cgt_error_detail` | See layout below | Caller-owned code, field and reason |

`RM_CGT_MAX_POINTS` is 32, the capacity of each wall.

## Status codes and error details

Success is 0. A failure with an argument is
`kind + 256 * (position + 1)`, where `position` is its 0-based position in the
C parameter list. Inputs, lengths and outputs all count. Without an associated
argument, the status is the kind alone.

| Constant | Kind | Name |
|---|---|---|
| `RM_CGT_OK` | 0 | `ok` |
| `RM_CGT_INVALID_INPUT` | 1 | `invalid_input` |
| `RM_CGT_NO_VALUE` | 2 | `no_value` |
| `RM_CGT_NULL_POINTER` | 3 | `null_pointer` |
| `RM_CGT_PANIC` | 4 | `panic` |
| `RM_CGT_UNKNOWN_ERROR` | 5 | `unknown_error` |

For example, equal bounds of 3 in `rm_cgt_simplest_between` give 1025:
`1 + 256 * (3 + 1)`. The offending C argument is `hi`, at position 3 after
`has_lo`, `lo`, `has_hi`. `rm_cgt_error_kind(1025)` returns 1 (the low byte,
`code & 255`); `rm_cgt_error_kind_name(1025)` takes the full code and returns
`"invalid_input"`. Decode the position with `code / 256 - 1` only for a code
that includes an argument. A bad dyadic exponent uses the position of its
containing dyadic pointer; the detail field remains the core name `exp`.

`int32_t rm_cgt_error_kind(int32_t code)` extracts the kind.
`const char *rm_cgt_error_kind_name(int32_t code)` names it (`"unknown"` for an
unrecognized kind). `const char *rm_cgt_version(void)` returns the crate version.
Returned strings are static and must not be freed or modified.
The library keeps no stored error state, so a code stays correct when a task
moves to another thread.

A nonnull `detail` receives the full code, core field name and reason, including
core error texts. The field identifies the core name; the code identifies the C
argument. Text fields are zero-terminated UTF-8, truncated at a character boundary
to leave room for the terminator. On success the entire detail is zero.
Use one detail struct for each call in progress; it must be aligned, writable,
and must not overlap any other argument. Null is allowed and does not itself
cause a null-pointer error.

`rm_cgt_error_detail` is 208 bytes on every supported target, with these offsets:

| Field | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

Numeric fields are valid only when their bit is present in `set`:
`RM_CGT_DETAIL_EXPECTED` = 1, `RM_CGT_DETAIL_FOUND` = 2,
`RM_CGT_DETAIL_INDEX` = 4, `RM_CGT_DETAIL_EXPECTED_VALUE` = 8,
`RM_CGT_DETAIL_FOUND_VALUE` = 16. This library's errors hold no numbers:
`set` and the five numeric payload fields are always 0. The reserved `double` fields
do not change the exact arithmetic API.

## Example

The gate compiles [capi/examples/example.c](../capi/examples/example.c) against
both libraries and compares each program's output with this block.

<!-- expected output of capi/examples/example.c -->
```text
nim_product(16, 16): 24
nim_inverse(2): 3
subtraction_grundy({1, 2}): 0 1 2 0 1 2 0 1
octal_period(0.77): 71 12
wythoff_pair(10): 16 26
blue_red_string_value({1, 0, 1}): 3/2^2
simplest_between(1/4, 3/4): 1/2^1
thermograph_of_number(3/4): mast 3/2^2 temperature -1/2^2
error: code 1025 kind 1 invalid_input position 3 (hi)
```
