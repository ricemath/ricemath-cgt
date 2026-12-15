Task CGT-ADA-8: write docs/ada.md, fix ada/alire.toml, add ada/examples and an AUnit test that ties the page to the example.
Plan: example package Cgt_Example (code and output are copied into docs/ada.md), a test that compares both with the page, a test that every public Ada function has a section.
Thermograph is not ported to Ada yet (part 7 left it open), so the page says "Not in this language" for it. Languages line in all pages and tools/check_pages.py now links docs/ada.md.
- start: read ada/src specs, check_pages.py, functions.md. gprbuild is available, so I can compile.
