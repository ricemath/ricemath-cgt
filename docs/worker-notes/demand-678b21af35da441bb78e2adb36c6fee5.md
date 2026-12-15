Port the thermograph and Wythoff public APIs to the existing Ada generic library.
Read the plan and existing Ada conventions, and add failing replay tests first.
Keep the existing exact arithmetic and error order; change only Ada files and this required note.
Run focused Ada tests and the repository gate, and record any remaining limitations.
Read Rust definitions/tests and Go Wythoff port; shared exact dyadic arithmetic is already present. Full thermograph construction plus replay exceeds the 400-line row budget; finish Wythoff with replay and Rust property tests at the allowed continuation boundary.
Added Wythoff replay and Rust property ports first, registered them in the existing AUnit runner. Confirmed the focused build fails because the new Ada package does not exist; implementing the exact 128-bit Newton iteration next.
Wythoff implementation now passes all 444 fixture rows and the Rust complementary-pair, exhaustive best-move, and full-width properties. Corrected Ada logical syntax/style diagnostics; verify formatting and the full gate next. Thermograph remains for a continuation within the fixed 400-line cap.
Formatted the library. Test-project formatting could not resolve AUnit through GNATformat; formatting the selected test files without a project instead. The full gate is running; the focused AUnit executable already passed.
Removed unrelated runner formatting to keep the change small. A truncated git-show response required restoring the runner tail from its earlier complete read; focused compilation passes again. Gate Rust tests are progressing.
