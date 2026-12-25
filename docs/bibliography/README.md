# Bibliography register

Every public function shows where its method comes from and how the code works. The statement must be
true, so a gap stays visible until it is closed. `tools/bibliography.py` checks the files below and
writes the generated ones. Run `python3 -I tools/bibliography.py --check` (the gate does) or `--write`.

## Files that people edit

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper,
  book, standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist
  `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the
  data were checked and the date, or "no".
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`;
  `["Type::*"]` covers the plain accessors of a type. Keys: `kind`, `method` =
  `docs/methods/<module>.md#<heading>`, `refs` = list of `{work, locator, read, via, role}`, `note`.
  `read` is `direct`, `via` (then `via` = the key of the work that was read) or `none`. `role` is
  formula, algorithm, constants, range or see-also.
- `kind` is published, textbook, derived (this repository derives it), definition (a definition or
  simple helper), algorithm, constants or same-as (a bulk, `_u`, `_into` or typed form; `of` = the
  plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the
  equation, the steps the code does, the valid range and errors, the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `first-gaps.txt`: the gap names at the start; it only gets shorter.
- `modules.txt`: the modules of `src/` that the check covers (one name for each line).

A function is complete when it is `definition` or `derived` with the definition or a full derivation
in its section (a derivation section has the word "Derivation"), or another kind with one ref that
has a locator (not `missing`) and `read` direct or via, or same-as a complete function. Fitted
coefficients cannot be derived. A work that nobody read has `read: none` and `locator: "missing"`.
A spec citation of a publication has `work: <key>`; its `read` may not say more than the register.

## Files that the tool writes (do not edit)

`works.bib`, `docs/pages/bibliography.md`, the `# References` part of each function's rustdoc, the
`**Sources:**` lines of `docs/pages/functions.md` and the lines between the bibliography marks of
`README.md`.
