# Excel XLL

The main page, with every function in plain words, is [excel.md](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md). This page keeps the install and technical text of the XLL.

## Install

The XLL supports **64-bit Excel for Windows only**.
It is not signed and is never code-signed. The build has
no signing step and requires no certificate.

### Build

Build the C static library with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-cgt-capi
```

### Install and unblock

Do these steps by hand on your Windows computer.

1. Copy `ricemath_cgt.xll` to a trusted folder under your control.
2. The add-in is never signed. For a downloaded file, right-click the XLL,
   choose **Properties**, tick **Unblock**, then choose **Apply** and **OK**.
   Unblock it before adding it to Excel. If Unblock is absent, the file may
   already be unblocked or may have no download mark.
3. Open 64-bit desktop Excel. Choose **File > Options > Add-ins**. In **Manage**,
   select **Excel Add-ins**, choose **Go**, then **Browse** and select the XLL.
   Enable its checkbox.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Verify that
   the file is the intended build from the maker of this library before enabling it. Organization
   policy may prevent unsigned add-ins; ask the local administrator if needed.

Load only one of the XLL and Office.js routes, since their function names overlap.
To unload, clear the add-in checkbox and close Excel before replacing its file.

## Which route

Use the Office.js add-in in `excel/` where supported by Excel on the web, Mac
and Windows. The XLL runs in Windows desktop Excel without a web server and
avoids the web bridge overhead on large sheets. No comparative speed benchmark
has been recorded. Both routes use the names `CGT.<ID>`: load only one route
in an Excel session.

## Functions

All values are dimensionless unless the table specifies tokens, coins, indices,
days or counts. Arguments called ranges are flattened row by row, except the
two-column graph edge range. A scalar integer is a one-cell range. Outputs with
several fields form a single horizontal array; use spill-capable Excel or select
the output range as an array formula in older desktop Excel.

Unsigned integers fit in 64 bits. Supply values beyond `9007199254740991` as
**decimal text**, because Excel numbers cannot preserve every larger integer.
Signed numerators fit in `int64_t`; use decimal text outside the safe numeric
range. Text contains digits only, with a leading minus for signed values; no
spaces, decimal point or plus sign. Large integer results are also decimal text.
The Blue-Red, tree and graph functions take numeric cells only.

`D` below means a two-cell dyadic `[numerator, exponent]`, representing
`numerator / 2^exponent`, with exponent from 0 to 62. `B` means an optional bound
`[present, numerator, exponent]`, with present 0 or 1; include all three fields
even for an absent bound. `W` means `[low, high]` unsigned 64-bit limbs of a
128-bit nimber or exponent. Flags are numeric 0 or 1. All indices are zero-based.
Every C function below is from the [C API](c-api.md), with output and error-detail
pointers supplied internally by the XLL.

| Excel name | Arguments and units; result | C function |
|---|---|---|
| `CGT.VERSION` | No arguments; returns the linked library version as text | `rm_cgt_version` |
| `CGT.BLUE_RED_STRING_VALUE` | Color range: 0 red, 1 blue, ground upward; returns D | `rm_cgt_blue_red_string_value` |
| `CGT.GREEN_TREE_VALUE` | Parent vertex indices, at most 256 edges, ground 0; returns nimber | `rm_cgt_green_tree_value` |
| `CGT.GREEN_GRAPH_VALUE` | Up to 256 rows of two endpoint indices in 0..256, ground 0; returns nimber | `rm_cgt_green_graph_value` |
| `CGT.NIM_PRODUCT` | a, b: nimbers; returns nimber product | `rm_cgt_nim_product` |
| `CGT.NIM_SQUARE` | a: nimber; returns square | `rm_cgt_nim_square` |
| `CGT.NIM_POWER` | a: nimber, e: exponent count; returns power | `rm_cgt_nim_power` |
| `CGT.NIM_INVERSE` | a: nonzero nimber; returns inverse | `rm_cgt_nim_inverse` |
| `CGT.NIM_SQRT` | a: nimber; returns square root | `rm_cgt_nim_sqrt` |
| `CGT.NIM_TRACE` | a: nimber; returns GF(2) value 0 or 1 | `rm_cgt_nim_trace` |
| `CGT.NIM_ORDER` | a: nonzero nimber; returns multiplicative order (powers) | `rm_cgt_nim_order` |
| `CGT.NIM_DISCRETE_LOG` | base, value: nimbers; returns exponent count | `rm_cgt_nim_discrete_log` |
| `CGT.NIM_IS_PRIMITIVE` | a: nimber; returns flag | `rm_cgt_nim_is_primitive` |
| `CGT.NIM_PRODUCT_128` | a, b: W nimbers; returns W product | `rm_cgt_nim_product_128` |
| `CGT.NIM_SQUARE_128` | a: W nimber; returns W square | `rm_cgt_nim_square_128` |
| `CGT.NIM_POWER_128` | a: W nimber, e: W exponent count; returns W power | `rm_cgt_nim_power_128` |
| `CGT.NIM_INVERSE_128` | a: nonzero W nimber; returns W inverse | `rm_cgt_nim_inverse_128` |
| `CGT.NIM_WINNING_MOVE` | Heaps in tokens; returns [found, heap index, tokens left] | `rm_cgt_nim_winning_move` |
| `CGT.MISERE_NIM_IS_P_POSITION` | Heaps in tokens; returns P-position flag | `rm_cgt_misere_nim_is_p_position` |
| `CGT.MOORE_NIM_IS_P_POSITION` | Heaps in tokens, k: count of heaps; returns P-position flag | `rm_cgt_moore_nim_is_p_position` |
| `CGT.STAIRCASE_NIM_WINNING_MOVE` | Coins by step; returns [found, step index, coins moved] | `rm_cgt_staircase_nim_winning_move` |
| `CGT.LASKER_NIM_GRUNDY` | n: heap tokens; returns Grundy nimber | `rm_cgt_lasker_nim_grundy` |
| `CGT.LASKER_NIM_IS_P_POSITION` | Heaps in tokens; returns P-position flag | `rm_cgt_lasker_nim_is_p_position` |
| `CGT.OCTAL_GRUNDY` | Code, prefix length in heap sizes; returns Grundy prefix | `rm_cgt_octal_grundy` |
| `CGT.OCTAL_PERIOD` | Code, prefix length in heap sizes; returns [found, start, period, Grundy prefix...] | `rm_cgt_octal_period` |
| `CGT.HEX_GRUNDY` | Hexadecimal code, prefix length in heap sizes; returns Grundy prefix | `rm_cgt_hex_grundy` |
| `CGT.SUBTRACTION_GRUNDY` | Subtraction set in tokens, prefix length in heap sizes; returns Grundy prefix | `rm_cgt_subtraction_grundy` |
| `CGT.SUBTRACTION_PERIOD` | Subtraction set in tokens; returns [start, period] in heap sizes | `rm_cgt_subtraction_period` |
| `CGT.BIRTHDAY` | D; returns birthday in days | `rm_cgt_birthday` |
| `CGT.SIMPLEST_BETWEEN` | lo, hi: B bounds; returns simplest D strictly between them | `rm_cgt_simplest_between` |
| `CGT.SIGN_EXPANSION` | D, capacity in signs; returns signs -1 or +1 | `rm_cgt_sign_expansion` |
| `CGT.FROM_SIGN_EXPANSION` | Signs -1 or +1; returns D | `rm_cgt_from_sign_expansion` |
| `CGT.CANONICAL_OPTIONS` | D; returns [has_left, has_right, left numerator, left exponent, right numerator, right exponent] | `rm_cgt_canonical_options` |
| `CGT.THERMOGRAPH_OF_NUMBER` | D; returns mast D, temperature D, left length, right length, then wall points | `rm_cgt_thermograph_of_number` |
| `CGT.WYTHOFF_PAIR` | k: pair index; returns [a, b] heap tokens | `rm_cgt_wythoff_pair` |
| `CGT.IS_WYTHOFF_P_POSITION` | a, b: heap tokens; returns P-position flag | `rm_cgt_is_wythoff_p_position` |
| `CGT.WYTHOFF_WINNING_MOVE` | a, b: heap tokens; returns [found, a, b] remaining tokens | `rm_cgt_wythoff_winning_move` |

Game codes can be a single text cell such as `0.77`, or a range of integer
character codes (for example 48, 46, 55, 55). Prefixes begin at heap size 0;
game prefix counts are at most 8189. General input ranges hold at most 8192
cells; sign capacity is at most 8192. Core limits can be smaller.
Each thermograph wall point is [temperature numerator, temperature exponent,
value numerator, value exponent], with all left points before all right points.
The general `thermograph` constructor is not exposed.

Enum numbers at the boundary: `xltypeNum=1`, `xltypeStr=2`, `xltypeErr=16`,
`xltypeMulti=64`, `xltypeInt=2048`; `xlerrValue=15`, `xlerrNum=36`;
`xlretSuccess=0`, `xlFree=16384`, `xlCoerce=16386`, `xlGetName=16393`,
`xlfRegister=149`. C status kinds are `OK=0`, `INVALID_INPUT=1`, `NO_VALUE=2`,
`NULL_POINTER=3`, `PANIC=4`, `UNKNOWN_ERROR=5` (the `RM_CGT_` prefix applies).
No worksheet argument requires an Excel ABI enum number.

## Errors

`#NUM!` means an invalid argument, an unrepresentable exact answer, or a missing
mathematical value, such as the inverse of zero. The corresponding C kinds are
`RM_CGT_INVALID_INPUT` and `RM_CGT_NO_VALUE`. `#VALUE!` covers other failures,
including a failed Excel coercion callback in the direct range functions, a
panic or an unexpected C error. Successful optional results use a found flag
rather than an error. Computation is exact; Excel's display formatting is separate.

## The declarations

`excel-xll/src/xll_abi.h` contains the project's own minimal declarations,
expressed as original text from the public Excel C API reference rather than
copied SDK code. No Microsoft SDK file is in the tree or fetched by the build.
The declarations are covered by this repository's `MIT OR Apache-2.0` licence;
no Microsoft SDK licence or SDK redistribution is required by this source tree.
No additional source locator is claimed here.

## Example

Put 3 and 2 into adjacent cells and pass that range to `CGT.BIRTHDAY`.

<!-- expected output of the XLL harness example -->
```text
CGT.NIM_PRODUCT(16, 16): 24
CGT.BIRTHDAY([3, 2]): 3
CGT.WYTHOFF_PAIR(10): 16 26
CGT.NIM_INVERSE(0): #NUM!
```

## Technical notes

### Build

Run from the repository root. Prerequisites are the repository gate tools,
`x86_64-w64-mingw32-gcc`, the installed Rust target `x86_64-pc-windows-gnu`,
and Wine for execution. The XLL steps skip missing cross-build prerequisites;
check the gate output to ensure those steps actually ran.

```sh
bash tools/gate.sh
```

It obtains the native link libraries with `cargo rustc --print native-static-libs`
(via the full target/package invocation in the gate), then links `xll.c` as a
shared library and `harness.c` as an executable with `--export-all-symbols`.
The output is `target/xll/ricemath_cgt.xll`; the test executable is
`target/xll/harness.exe`. No signing step or certificate placeholder is needed.
A successful full gate ends with `GATE GREEN`.

Compile-time size checks pin UTF-16 `XCHAR` to 2 bytes, `XLOPER12` to 32 bytes,
and its type field offset to 24 bytes. These checks protect the chosen 64-bit
layout; the Wine harness simulates Excel callbacks and is not a substitute for
an owner's installation check in real Excel.

### Lint and tests

The gate uses GCC C11, `-O2`, `-fanalyzer` and these warning flags, all as errors:

```text
-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2
-Wundef -Wnull-dereference -Wdouble-promotion -Wvla
```

It runs clang-tidy with `excel-xll/.clang-tidy` and the MinGW system include
path, and cppcheck with `--platform=win64`, warning/style/performance/portability
checks and `--error-exitcode=1`, when these tools are installed. A lint exception
uses `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>` on
the smallest applicable item. `docs.c` is included by the harness so it shares
the gate's compilation and lint checks without another build rule. That include
carries one `bugprone-suspicious-include` exception: the checks stay in this
translation unit.

The harness checks registration, argument coercion, error mapping, integer
limits and exact fixture replay through exported UDFs. It requires coverage
of each registered function. It also checks that each Excel ID has exactly one
function table row here and that the following example matches exported results,
reporting the first differing line. Given an edited example line, running this
harness must fail and print both the document and actual line.

The gate generates `target/xll/fixture_results.tsv`, then runs from the root:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_cgt.xll target/xll/fixture_results.tsv tests/fixtures
```

The Wine prefix is local to `target/xll/wine`; the DLL overrides disable Wine's
Mono and HTML components. No Excel installation is required for this harness.

### Example

`excel-xll/tests/docs.c` calls the exported UDFs from three modules (nim, surreal
and Wythoff), then an inverse-of-zero error case. Numeric output uses 12
significant digits (`%.12g`). Brackets here describe cell ranges; in a worksheet,
put 3 and 2 into adjacent cells and pass that range to `CGT.BIRTHDAY`.
The harness prints these four lines alongside its replay and summary diagnostics.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.
