Continue the existing Python ctypes implementation and resolve retained gate findings.
Inspect current C exports and gate checks before making minimal corrective edits.
Run focused Python checks and the declared full gate; preserve acceptance criteria.
Initial inspection: Python lint passes; retained allow attribute is absent. Checking header generation, refurb, and the full gate.
Focused checks pass: 46 Python tests in 0.49s, Ruff check/format, refurb, and generated-header validation. Full gate is running; no source correction needed so far.
Refurb exits 0 in its supported text format; --format json fails because this installed version supports only text/github. The structured-report finding does not reproduce as a code lint error.
