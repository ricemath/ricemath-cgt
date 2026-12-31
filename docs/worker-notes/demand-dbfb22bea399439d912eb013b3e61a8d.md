I will inspect install pages and existing page checks for registry availability wording.
I will update only task-authorized files, placing install commands before source-build steps.
I will run focused page checks and the relevant changed tests, not the full gate.
Updated Java, VB and Kotlin install sections and aligned the C# NuGet command with version 0.1.2.
Added a registry-absence check to check_pages.py; its test confirms failures name the page.
Focused page and user-text checks pass. I am scanning remaining user pages for release-availability wording now.
Final focused checks pass: check_pages.py (self-test and all pages), check_user_text.py (self-test and full scan), and git diff --check.
The registry wording scan leaves only the Python platform matrix and release-workflow mechanics; both are intentionally preserved. Work is complete without running the full gate.
