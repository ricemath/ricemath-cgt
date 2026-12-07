# @ricemath/cgt

Combinatorial game theory from the Rust crate `ricemath-cgt`, compiled to WebAssembly. The JavaScript
wrapper only moves values in and out of the module; the module computes every result.

```sh
npm install @ricemath/cgt
```

Node 22 or later. `load()` with no argument loads the `cgt.wasm` file of the package:

```js
import { load, CgtError } from '@ricemath/cgt';

const m = await load();
console.log(m.version);
console.log(m.f64.nimProduct(2n, 3n)); // 1n
try {
  m.f64.nimPower(2n, -1n);
} catch (e) {
  if (e instanceof CgtError) console.log(e.status, e.message);
}
```

`load(bytes)` still takes the module bytes (an `ArrayBuffer`, a typed array or a
`WebAssembly.Module`) when you serve the file yourself. In a browser, `load()` fetches `cgt.wasm` from
the URL next to `cgt.js`.

The full API is in [docs/wasm.md](https://github.com/ricemath/ricemath-cgt-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your choice: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
