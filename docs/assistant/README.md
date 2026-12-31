# Assistant function catalogue

`functions.json` describes the 36 plain public functions of `pyrmathcgt`. Entries are sorted by
function name. The seven groups cover nimber arithmetic, nim positions, take-away games, finite
surreal numbers, Hackenbush, Wythoff games and number thermographs. Methods of classes are not
plain functions. There are no `_f32`, `_u`, `_propagate`, `_batch` or `_exact` forms in this API;
128-bit functions are separate public entries.

Descriptions, ranges, units and result meanings follow `docs/pages/functions.md`, `spec/`, the
Python documentation and `docs/bibliography/functions.toml`. Spreadsheet aliases follow
`docs/excel.md`. The `source` field is a work key from the bibliography, `definition` for a
specification by definition, or `derivation` for a method registered as derived. A work key does
not claim its text was read: the bibliography retains its read status and missing citations.
No external source was added for this catalogue. The root README has no function notice to copy.

A unit of `1` means a pure number or an encoding without a physical unit. Pile sizes and allowed
take-away amounts count tokens. A birthday counts days in the construction of surreal numbers.
Compound result meanings identify their components, including token counts and zero-based indices.
Every entry answers its stated question in one call, so `whole_task` is true.

Examples encode a `Dyadic` as an object with `num` and `exp`. A tuple becomes a JSON array; a
record becomes an object with its fields. Functions that write a caller-owned `out` list use
`{"return": ..., "out": [...]}` as their example result. This checks both the return value and
all output buffer entries. Each run copies its arguments before calling the function, so stored
example inputs remain unchanged. Outputs are generated through the Python API, not fixture edits.

With the C library built, run from the repository root:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathcgt --write
PYTHONPATH=python python3 tools/check_assistant.py pyrmathcgt --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathcgt
PYTHONPATH=python python3 -m pytest -q python/tests/test_assistant.py
```

The write command records example results and copies the catalogue into the Python package.
Both catalogue copies use one entry per line to keep the task within its added-line limit.
The ordinary check compares the copies and runs every example and every question. The self-test
checks that a missing function, a wrong result and an unanswerable question are detected.
`questions.tsv` contains 36 plain questions, spanning all seven groups. Each expected function
must appear in the first three results of the supplied weighted word search.

`python/pyproject.toml` includes `pyrmathcgt/assistant.json` in wheels and source packages. The
resource test opens it with `importlib.resources.files("pyrmathcgt")` and compares its bytes with
the documentation. The assistant gate part also runs this test against the installed wheel,
from outside the Python source folder. Discovery accepts both ctypes Python functions and
installed pyo3 builtin functions.
