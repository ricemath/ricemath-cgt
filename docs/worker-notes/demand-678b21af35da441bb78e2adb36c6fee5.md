Port the thermograph and Wythoff public APIs to the existing Ada generic library.
Read the plan and existing Ada conventions, and add failing replay tests first.
Keep the existing exact arithmetic and error order; change only Ada files and this required note.
Run focused Ada tests and the repository gate, and record any remaining limitations.
Read Rust definitions/tests and Go Wythoff port; shared exact dyadic arithmetic is already present. Full thermograph construction plus replay exceeds the 400-line row budget; finish Wythoff with replay and Rust property tests at the allowed continuation boundary.
Added Wythoff replay and Rust property ports first, registered them in the existing AUnit runner. Confirmed the focused build fails because the new Ada package does not exist; implementing the exact 128-bit Newton iteration next.
