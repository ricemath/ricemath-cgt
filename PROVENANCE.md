# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | route X values of the Wythoff pairs (`floor(k phi)` at 60 digits), imported by `tools/oracle/formulas.py` |
| Berlekamp, Conway and Guy, Winning Ways for your Mathematical Plays; Conway, On Numbers and Games; Siegel, Combinatorial Game Theory | as published | books (cite) | text | the theory of every module; not read for the seed (`read: none`) |
| Bouton (nim), Moore (Nim_k), Wythoff, Guy and Smith (octal games), Lenstra (nim multiplication) | as published | papers (cite) | text | the rules of `nimpos`, `wythoff`, `octal`, `nim`; not read for the seed (`read: none`) |
| CGSuite | not read | GPL-3.0 | nothing | named as the only other combinatorial game library (PLAN.md); GPL: do not read, run or copy |

The Rust code is written new from the mathematical definitions. The method details (the half split
of the nim product, the window cycle search of the subtraction games, the certificate search of the
octal games, the integer Wythoff pairs, the breakpoint construction of the thermographs, the limits
and the error rules) were written in the seed session and checked against the oracle.

The oracle is Python integers and fractions written in the seed session (`tools/oracle/formulas.py`).
mpmath was called for values with the system Python of the seed machine (3.14.4); its source was not
read. The oracle environment `ricemath-oracles` was not used: none of its packages has a function of
this crate.

Do not read (owner rule, see `AGENTS.md`): CGSuite and any other GPL or LGPL code, Numerical Recipes
(any edition, also its code). Their existence may be named; their text and code may not be read or
copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library,
of Numerical Recipes or of CGSuite while writing this repository. Nothing was downloaded. Books and
papers are cited with `read: none`.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
