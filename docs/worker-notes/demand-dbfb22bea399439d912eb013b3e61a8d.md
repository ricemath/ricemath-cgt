I will inspect install pages and existing page checks for registry availability wording.
I will update only task-authorized files, placing install commands before source-build steps.
I will run focused page checks and the relevant changed tests, not the full gate.
Updated Java, VB and Kotlin install sections and aligned the C# NuGet command with version 0.1.2.
Added a registry-absence check to check_pages.py; its test confirms failures name the page.
Focused page and user-text checks pass. I am scanning remaining user pages for release-availability wording now.
