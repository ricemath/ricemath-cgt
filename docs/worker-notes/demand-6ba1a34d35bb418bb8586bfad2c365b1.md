I will inspect the merged Perl error and dyadic implementation against the Rust API.
I will add failing regression tests before correcting any gaps, within the named Perl paths.
I will run focused Perl tests and the project gate, recording replay counts and limitations.
The merged implementation already contains all six task files. CodeGraph has no indexed symbols; inspected the named sources directly.
Found malformed lint exceptions, 491 lines in the new files, and an export expectation conflict in protected perl/t/00-dist.t. Requested the owners choice while correcting independent defects.
Added regression tests first: relative tolerance accepted an infinite reference and opposite infinities; both failed before the fix.
Fixed nonfinite comparison, zero normalization, argument unpacking, regex capture scope, filehandle lifetime, and named lint exceptions. Focused Test2 suite passes 55 assertions; six fixture tables contain 2329 rows.
The full gate passed initial fixture, specification, Rust lint, C lint, and Python lint checks and is now running the Rust tests. Perl lint passes for every changed Perl file.
