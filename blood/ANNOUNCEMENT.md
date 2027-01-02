Status: draft for the owner. Not posted.

Before a post, the owner checks:

- the repository is public;
- the tag or commit of the install line exists (`git tag -l` shows no tag for this package version yet; use a commit hash, or a tag that exists on the day of the post);
- the rules of each venue were read again on the day of the post;
- the Blood version of the text is still the tested one (Blood 0.0.25).

Nothing was posted, sent or submitted in the run that wrote this file. No account was made. No issue, discussion or pull request was opened.

## Venues

The run had no web access. No venue page was read. Each venue below is marked `not read in this run`. The links are the pages that the task names as the places to read. The rules, the account need and the form of each venue are not known from this run.

### Blood project repository (https://github.com/anomalyco/blood)

- Name: Blood project repository.
- Link: https://github.com/anomalyco/blood
- What it is: the source and the pages of the Blood language project.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form (length, title, tags): not read in this run.
- Date the page was read: not read in this run.

### Blood project discussions (https://github.com/anomalyco/blood/discussions)

- Name: Blood project discussions.
- Link: https://github.com/anomalyco/blood/discussions (the link was not read; the page of the project names it only if the run reads it).
- What it is: not read in this run.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form (length, title, tags): not read in this run.
- Date the page was read: not read in this run.

### Blood project contribution rules, package list, chat or forum

- Name: the contribution rules, the list of packages and any chat or forum that the Blood project names.
- Link: not read in this run.
- What it is: not read in this run.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form (length, title, tags): not read in this run.
- Date the page was read: not read in this run.

### General news of programming languages

Not named by any page that this run read. Not listed.

### Repository issues page (for faults, not for an announcement)

- Name: issues page of this repository.
- Link: https://github.com/ricemath/ricemath-cgt/issues (named in README.md).
- What it is: where a fault in this package is reported.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form (length, title, tags): not read in this run.
- Date the page was read: not read in this run.

## Texts

### Short text (at most 280 characters)

ricemath-cgt for Blood: exact combinatorial game maths in native Blood, with no C and no Rust code. 43 functions and methods are ported, and each gives the same bits as the Rust library in the repository tests. Tested with Blood 0.0.25. Blood is pre-alpha. This package is young. MIT OR Apache-2.0.

### Paragraph text

ricemath-cgt is a native Blood package for exact combinatorial game calculations: nimber arithmetic, winning moves in nim and Wythoff's game, Grundy values, surreal numbers, thermographs and Hackenbush. It declares no capabilities and contains no C code. Each ported function gives the same bits as the Rust library in the tests of the repository. The package is tested with Blood 0.0.25. Blood is pre-alpha, and this package is young. The licence is MIT OR Apache-2.0.

### Long text

Title: ricemath-cgt for Blood: exact combinatorial game maths

ricemath-cgt is a library for exact combinatorial game calculations. It is a native Blood package now. It does nimber arithmetic, winning moves in nim and Wythoff's game, Grundy values, surreal numbers, thermographs and Hackenbush.

The package is written in Blood only. It declares no capabilities, with `caps: []`. It contains no C code. It calls no C library and no Rust library.

Each ported function gives the same bits as the Rust library. The tests of the repository check this. The package has 43 entries in its function list. They are functions and methods. Some functions are not ported. These are the number forms whose names end in `_ratio`, `_i64`, `_u` and `_propagate`. They need the shared number types as a Blood package.

The package is tested with Blood 0.0.25. Blood is pre-alpha. It changes often, and it is not for production use. This package is young, so expect changes.

The licence is MIT OR Apache-2.0.

To add the package, run this line in the folder of your own Blood package, then run `blood pkg lock`:

    blood pkg add github:ricemath/ricemath-cgt@TAG-OR-COMMIT --path blood/cgt

To report a fault in this package, use the issues page of the repository: https://github.com/ricemath/ricemath-cgt/issues. A fault in the Blood compiler is described in blood/COMPILER-BUGS.md.

## Proof of each statement and number

- Name of the library and its content (nimber arithmetic, winning moves in nim and Wythoff's game, Grundy values, surreal numbers, thermographs, Hackenbush): README.md:7 and blood/README.md:7 (this line is the library description of the repository README; the Blood README has the same content in its headings).
- Native Blood package, no C code, no Rust library call: README.md:7 ("It is written in Blood only: it calls no C library and no Rust library."); blood/cgt/package.blood (`caps: []`, no C file in blood/cgt/).
- `caps: []`: blood/cgt/package.blood.
- Same bits as the Rust library in the tests: blood/check/ (table replay that compares the inputs with the Rust library); blood/cgt/wythoff_tests.blood:4 (comment on the replay); blood/PERFORMANCE.md:93 ("629-line Rust table replay").
- 43 entries: count of the `###` headings in blood/README.md (43).
- Not ported, the endings `_ratio`, `_i64`, `_u` and `_propagate`: blood/README.md:623 (line `Not in this language:`).
- Blood 0.0.25: blood/README.md:5; blood/PERFORMANCE.md:21 (`Compiler: blood 0.0.25.`); `blood --version` in this run printed `blood 0.0.25`.
- Blood is pre-alpha and not for production use: blood/README.md:5.
- This package is young: blood/cgt/package.blood (version `0.1.2`); the repository's tags (`git tag -l`) are v0.1.0, v0.1.1, c-v0.1.2, go/v0.1.2 and py-v0.1.2. No tag for the Blood package is named in the text.
- Licence MIT OR Apache-2.0: Cargo.toml:7 (`license = "MIT OR Apache-2.0"`); LICENSE-APACHE; LICENSE-MIT.
- Install line: blood/README.md, section Install (`blood pkg add github:ricemath/ricemath-cgt@COMMIT --path blood/cgt`). The texts write `TAG-OR-COMMIT` in the place of `COMMIT`; the owner fills it before a post. `blood guide packages` (run in this run) states that `github:owner/repo@v1.0.0` takes a Git tag or a 40-hex SHA.
- Fault report, package: README.md:1121 (link to the issues page).
- Fault report, compiler: blood/COMPILER-BUGS.md (file exists; its first line starts `# Blood compiler faults`).
- No speed number in the texts. Any speed number must come from blood/PERFORMANCE.md with its conditions; none is used here.
- No tag or release is named in the texts. `git tag -l` shows v0.1.0, v0.1.1, c-v0.1.2, go/v0.1.2 and py-v0.1.2.
