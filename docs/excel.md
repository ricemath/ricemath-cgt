# Excel Office.js add-in

## Status

The local add-in is private. Nothing is published to AppSource or npm.
The Office.js chain provides 37 custom functions; the Excel XLL chain follows it
and is documented separately in [excel-xll.md](excel-xll.md).
No Excel host is needed for the Node checks below. Sideloading remains an owner check.

## Functions

Every Excel name uses namespace `CGT`. Worksheet numbers are double precision only;
there is no single-precision interface. The Rust engine still computes exact integers
and dyadic rationals. Input integers must be exactly representable, within
`0..2^53-1` unless a row gives a smaller or signed range. Large integer results are
returned as decimal digit text, not rounded worksheet numbers; that text is not an
accepted wide-integer input. Nimbers are dimensionless field values.

A range is flattened row by row unless the row requires pairs. A dyadic is two cells:
signed numerator and exponent, representing `numerator / 2^exponent`; exponent is
in `0..62`. Output dyadic numerators can also be digit text. Booleans display as
`TRUE` or `FALSE`. Matrix results spill into adjacent cells, which must be empty.
The table lists argument order and Rust module functions under `ricemath_cgt`.

| Excel name | Arguments, units and ranges | Rust function |
| ---------- | --------------------------- | ------------- |
| `CGT.BLUE_RED_STRING_VALUE` | `blue`: Edge flags, row by row: 1 blue, 0 red; empty gives zero. | `hackenbush::blue_red_string_value` |
| `CGT.GREEN_TREE_VALUE` | `parent`: Parent vertex indices, row by row, at most 256 edges; entry i-1 is in 0..i-1. | `hackenbush::green_tree_value` |
| `CGT.GREEN_GRAPH_VALUE` | `edges`: At most 256 rows of two vertex indices in 0..256; vertex 0 is ground. | `hackenbush::green_graph_value` |
| `CGT.NIM_PRODUCT` | `a`: Nimber, whole number in 0..2^53-1 (exact worksheet input).<br>`b`: Nimber, whole number in 0..2^53-1 (exact worksheet input). | `nim::nim_product` |
| `CGT.NIM_SQUARE` | `a`: Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | `nim::nim_square` |
| `CGT.NIM_POWER` | `a`: Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input).<br>`e`: Dimensionless exponent, whole number in 0..2^53-1 (exact worksheet input). | `nim::nim_power` |
| `CGT.NIM_INVERSE` | `a`: Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input). | `nim::nim_inverse` |
| `CGT.NIM_SQRT` | `a`: Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | `nimfield::nim_sqrt` |
| `CGT.NIM_TRACE` | `a`: Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | `nimfield::nim_trace` |
| `CGT.NIM_ORDER` | `a`: Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input). | `nimfield::nim_order` |
| `CGT.NIM_DISCRETE_LOG` | `base`: Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input).<br>`a`: Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input). | `nimfield::nim_discrete_log` |
| `CGT.NIM_IS_PRIMITIVE` | `a`: Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | `nimfield::nim_is_primitive` |
| `CGT.NIM_PRODUCT_128` | `a`: Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input).<br>`b`: Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | `nimfield::nim_product_128` |
| `CGT.NIM_SQUARE_128` | `a`: Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | `nimfield::nim_square_128` |
| `CGT.NIM_POWER_128` | `a`: Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input).<br>`e`: Dimensionless exponent, whole number in 0..2^53-1 (exact worksheet input). | `nimfield::nim_power_128` |
| `CGT.NIM_INVERSE_128` | `a`: Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input). | `nimfield::nim_inverse_128` |
| `CGT.LASKER_NIM_GRUNDY` | `n`: Token count, whole number in 0..2^53-1 (exact worksheet input). | `nimpos::lasker_nim_grundy` |
| `CGT.NIM_WINNING_MOVE` | `heaps`: Token counts, row by row, whole numbers in 0..2^53-1; empty allowed. | `nimpos::nim_winning_move` |
| `CGT.MISERE_NIM_IS_P_POSITION` | `heaps`: Token counts, row by row, whole numbers in 0..2^53-1; empty allowed. | `nimpos::misere_nim_is_p_position` |
| `CGT.MOORE_NIM_IS_P_POSITION` | `heaps`: Token counts, row by row, whole numbers in 0..2^53-1; empty allowed.<br>`k`: Maximum heaps changed per move, whole number in 1..2^32-1. | `nimpos::moore_nim_is_p_position` |
| `CGT.STAIRCASE_NIM_WINNING_MOVE` | `coins`: Token counts, row by row, whole numbers in 0..2^53-1; empty allowed. | `nimpos::staircase_nim_winning_move` |
| `CGT.LASKER_NIM_IS_P_POSITION` | `heaps`: Token counts, row by row, whole numbers in 0..2^53-1; empty allowed. | `nimpos::lasker_nim_is_p_position` |
| `CGT.OCTAL_GRUNDY` | `code`: Text 0. followed by 1..32 octal digits, ending nonzero.<br>`out`: Number of heap sizes, whole number in 0..16777216. | `octal::octal_grundy` |
| `CGT.OCTAL_PERIOD` | `code`: Text 0. followed by 1..32 octal digits, ending nonzero.<br>`out`: Number of heap sizes, whole number in 0..16777216. | `octal::octal_period` |
| `CGT.HEX_GRUNDY` | `code`: Text d0. followed by 1..32 lowercase hex digits; d0 is 0, 4, 8 or c; ending nonzero, or a single 0 when d0 is nonzero.<br>`out`: Number of heap sizes, whole number in 0..16777216. | `octal::hex_grundy` |
| `CGT.SUBTRACTION_GRUNDY` | `set`: Removable token counts, row by row, nonempty, strictly increasing integers in 1..64.<br>`out`: Number of heap sizes, whole number in 0..16777216. | `subtraction::subtraction_grundy` |
| `CGT.SUBTRACTION_PERIOD` | `set`: Removable token counts, row by row, nonempty, strictly increasing integers in 1..64. | `subtraction::subtraction_period` |
| `CGT.BIRTHDAY` | `x`: Two cells: signed whole numerator in -(2^53-1)..2^53-1, exponent in 0..62; value numerator/2^exponent. | `surreal::birthday` |
| `CGT.SIMPLEST_BETWEEN` | `lo`: Two cells: signed whole numerator within 2^53-1 in magnitude, exponent 0..62; empty means no bound.<br>`hi`: Two cells in the same units and range as lo; empty means no bound; otherwise hi must exceed lo. | `surreal::simplest_between` |
| `CGT.SIGN_EXPANSION` | `x`: Two cells: signed whole numerator within 2^53-1 in magnitude, exponent 0..62; value numerator/2^exponent.<br>`out`: Sign capacity, whole number in 0..16777216, at least the birthday. | `surreal::sign_expansion` |
| `CGT.FROM_SIGN_EXPANSION` | `signs`: Dimensionless signs -1 or +1, row by row; empty gives zero. | `surreal::from_sign_expansion` |
| `CGT.CANONICAL_OPTIONS` | `x`: Two cells: signed whole numerator within 2^53-1 in magnitude, exponent 0..62; value numerator/2^exponent. | `surreal::canonical_options` |
| `CGT.THERMOGRAPH_OF_NUMBER` | `x`: Two cells: signed whole numerator within 2^53-1 in magnitude, exponent 0..62; value numerator/2^exponent. | `thermograph::thermograph_of_number` |
| `CGT.THERMOGRAPH` | `left`: Nonempty rows of signed whole numerators within 2^53-1 in magnitude and exponents 0..62; game values numerator/2^exponent.<br>`right`: Nonempty rows in the same units and range as left; scaffolds must meet for temperature at least -1. | `thermograph::thermograph` |
| `CGT.WYTHOFF_PAIR` | `k`: Pair index, whole number in 0..2^53-1. | `wythoff::wythoff_pair` |
| `CGT.IS_WYTHOFF_P_POSITION` | `a`: Token count, whole number in 0..2^53-1.<br>`b`: Token count, whole number in 0..2^53-1. | `wythoff::is_wythoff_p_position` |
| `CGT.WYTHOFF_WINNING_MOVE` | `a`: Token count, whole number in 0..2^53-1.<br>`b`: Token count, whole number in 0..2^53-1. | `wythoff::wythoff_winning_move` |

Scalar nimber operations return one integer or digit-text cell; predicates return
one boolean. `BLUE_RED_STRING_VALUE`, `SIMPLEST_BETWEEN`, and `FROM_SIGN_EXPANSION`
return one numerator/exponent row. `WYTHOFF_PAIR` returns two heap counts.
Winning moves return one row: found, zero-based heap or step index, new heap size
(coins moved for staircase); Wythoff instead returns found and the two new heap
counts. Check found before using other fields; false means no winning move.

`OCTAL_GRUNDY`, `HEX_GRUNDY`, and `SUBTRACTION_GRUNDY` return columns indexed from
the empty heap. `OCTAL_PERIOD` returns one row: found, start, period, then values;
false means no period was certified in that prefix. `SUBTRACTION_PERIOD` returns
start and period. `SIGN_EXPANSION` returns a column of signs. `CANONICAL_OPTIONS`
returns has-left, has-right, left numerator/exponent, right numerator/exponent;
absent options use `0,0`.

Both thermograph functions return one row: mast numerator/exponent, temperature
numerator/exponent, left-point count, right-point count, then left points followed
by right points. Each point is time numerator/exponent and value numerator/exponent.
`THERMOGRAPH` accepts numeric options only; the general wasm tree interface is not
exposed here. Core constraints still apply: scaffolds must meet at temperature
at least `-1`, and a result outside the exact engine types is an error. For octal
codes the first digit after the point must not permit splitting without taking
(bit 4); syntax alone does not make a code valid.

## Errors

| Condition | Excel cell | Hover message |
| --------- | ---------- | ------------- |
| Invalid argument or exact result unavailable (`InvalidInput`, `NoValue`) | `#NUM!` | `field: reason` |
| Other wasm ABI status, including bad call or panic status | `#VALUE!` | `field: reason` |

The input field comes from the Rust error detail, or the function input label
when that field is empty. Hover over the error cell to read the message.
`#N/A` is reserved in the runtime mapping but no current core status selects it.
Exceptions other than wrapper `CgtError` pass through; a wasm trap or failed load
is not converted by this mapping. Fix invalid inputs before retrying; never treat
an unavailable exact result as zero.

## How it works

`excel/src/functions.html` loads Office.js and the compiled `register.js` ES module.
The manifest selects this shared runtime page with a long lifetime. After
`Office.onReady`, registration fetches the wasm module beside that page, calls
`load` and `setEngine`, installs the Office error factory, and associates every ID.
TypeScript validates worksheet inputs, calls the local wasm wrapper, and turns
exact results into cells; no mathematical algorithm is duplicated.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json`
from the function JSDoc. Metadata supplies names, descriptions, parameter types
and matrix shapes. `functions-json --check` rejects drift. The Rust bits are built
from `wasm/`, using `capi/` and the exact core `src/`. The build rewrites TypeScript
relative imports to JavaScript, copies the shared page, metadata and manifest, and
includes the wasm file when built. The wrapper has no runtime npm dependency.

## Build and sideload

These are **owner steps**, run from the repository root. The gate does not install
a Rust target, start an HTTPS server, sideload into Excel, or run online validation.
Use Node 22 with TypeScript stripping support (22.6 or later), Rust, and the host
JavaScript tools below. Install the target if needed:

```sh
rustup target add wasm32-unknown-unknown
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-cgt-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_cgt_wasm.wasm target/wasm/ricemath_cgt_wasm.wasm
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
node excel/tools/addin.mjs build target/excel/dist
```

Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, with a
certificate trusted by the Excel host. Keep the directory layout: the page is
`/excel/src/functions.html`, metadata is `/excel/generated/functions.json`, and
the wasm module is `/excel/src/ricemath_cgt_wasm.wasm`. Manifest URLs are local
sideload placeholders, not published service URLs. The source manifest checker
currently requires this localhost origin.

In an Excel host supporting CustomFunctionsRuntime and SharedRuntime 1.1, use
**Insert > Add-ins > Upload My Add-in**, choose `target/excel/dist/manifest.xml`,
then enter `=CGT.NIM_PRODUCT(2,3)`. Menu availability depends on host and tenant policy.
The online `office-addin-manifest validate target/excel/dist/manifest.xml` is a separate
owner check; the gate performs only local manifest checks.

## Lint and tests

Install development tools outside the repository as an owner step:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The gate uses that prefix, or `RICEMATH_JS_TOOLS` when set. It never runs `npm install`.
Run `tools/gate.sh` from the root; success ends with `GATE GREEN`. Its Excel steps are:

1. Check generated `functions.json` against the JSDoc.
2. Run `tsc --strict --noEmit` for source and Node tests (when Node types exist).
3. Run typescript-eslint strict checks and `prettier --check excel`; check exception syntax even without eslint.
4. Check manifest XML, version, namespace, resources and local URLs.
5. Run every `excel/tests/*.test.ts` under Node over the built wasm module, with native fixture results.
6. Build the add-in into `target/excel/dist`.

Missing optional tools or the wasm target produce explicit `SKIPPED:` lines.
TypeScript is erasable; runtime tests use `--experimental-strip-types`.
A lint exception has exactly this form, with the actual rule and reason:
`// eslint-disable-next-line <rule> -- <reason>`.
Do not weaken lint configuration. The example receives separate strict type and
lint checks during this documentation change; the gate checks its formatting.

`docs.test.ts` runs the example with `RICEMATH_CGT_WASM`, compares every output
line with the block below, checks that the source block matches the file, and
checks all generated IDs appear in this document. A changed output line produces
a diagnostic with its document line number. Other Excel tests cover registration,
fixture equality, validation, manifest failures and build assets.
No Excel instance or network connection is needed for these Node tests.

## Example

Run after building the wasm module:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_cgt_wasm.wasm
```

Array constants use comma-separated columns; worksheet locales can use different
separators. Spilled rows appear as cells separated by two spaces. Numbers use
12 significant digits; digit-text results retain all digits. The `#NUM!` row is
an actual invalid inverse. The last row calls an unknown wasm ABI name to demonstrate
`#VALUE!`; it is a diagnostic, not an Excel formula or registered custom function.
Messages follow the cell codes.

<!-- expected output of excel/examples/example.ts -->

```text
Formula / diagnostic                       | Result
=CGT.NIM_PRODUCT(12345,6789)               | 8226
=CGT.BLUE_RED_STRING_VALUE({1,0,1})        | 3  2
=CGT.SUBTRACTION_PERIOD({1,3})             | 0  2
=CGT.BIRTHDAY({3,1})                       | 3
=CGT.WYTHOFF_PAIR(10)                      | 16  26
=CGT.NIM_INVERSE(0)                        | #NUM!: a: the nimber 0 has no inverse
ABI diagnostic (unknown function)          | #VALUE!: example: unknown function name: unknown
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/cgt.js";
import { call, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

type Cell = number | string | boolean;
function format(value: Cell | Cell[][]): string {
  if (Array.isArray(value))
    return value.map((row): string => row.map(format).join("  ")).join("; ");
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  return typeof value === "number" ? String(Number(value.toPrecision(12))) : value;
}
function print(formula: string, compute: () => Cell | Cell[][]): void {
  let result: string;
  try {
    result = format(compute());
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    result = error.message;
  }
  console.log(`${formula.padEnd(42)} | ${result}`);
}
const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
const module = await load(await readFile(path));
setEngine(module);
console.log(`${"Formula / diagnostic".padEnd(42)} | Result`);
print("=CGT.NIM_PRODUCT(12345,6789)", (): Cell => functions.nim_product(12345, 6789));
print("=CGT.BLUE_RED_STRING_VALUE({1,0,1})", (): Cell[][] =>
  functions.blue_red_string_value([[1, 0, 1]]),
);
print("=CGT.SUBTRACTION_PERIOD({1,3})", (): Cell[][] => functions.subtraction_period([[1, 3]]));
print("=CGT.BIRTHDAY({3,1})", (): Cell => functions.birthday([[3, 1]]));
print("=CGT.WYTHOFF_PAIR(10)", (): Cell[][] => functions.wythoff_pair(10));
print("=CGT.NIM_INVERSE(0)", (): Cell => functions.nim_inverse(0));
// Exercise the ABI error mapping without changing the worksheet functions.
print("ABI diagnostic (unknown function)", (): Cell[][] =>
  call((): Cell[][] => [Array.from(module.f64.call("unknown", []))], "example"),
);
```
