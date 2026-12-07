# pyrmcgt

Exact combinatorial game theory for Python: nim arithmetic, Wythoff, Grundy values,
surreal dyadics and thermographs. The package calls the C library of the Rust crate
`ricemath-cgt` through ctypes; each wheel holds that library in `pyrmcgt/_lib/`.

```sh
pip install pyrmcgt
```

```python
import pyrmcgt

print(pyrmcgt.nim_product(2, 3))
```

Licensed under MIT OR Apache-2.0.
