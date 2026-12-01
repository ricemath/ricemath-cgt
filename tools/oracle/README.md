# tools/oracle

Python tools that make the fixtures. They need mpmath (the system Python of the seed machine has it).
The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The oracle: route O (the definitions and standard methods in Python integers and fractions) and route S (a second method per function: the bitwise nim product from the Fermat 2-powers and the mex table, brute force over game positions, the Sprague-Grundy test with a nim heap, Floyd's cycle method, the day-by-day table of surreal numbers, the pointwise thermograph) and route X (mpmath for the Wythoff pairs). |
| `gen_fixtures.py` | The inputs (edge values, seeded random values, the hard cases), the rows of every function, the error rows. Writes `exact.tsv` and `MANIFEST`. It stops when route S or X differs from route O. |

Run from the repository root (about 60 seconds):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails
until the generator is run again. Function rows do not run it and do not edit this directory.
