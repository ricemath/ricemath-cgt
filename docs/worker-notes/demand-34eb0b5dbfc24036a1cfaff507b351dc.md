I will inspect the workflow checker and its focused tests, then split the complex job check into small helpers.
I will preserve the existing validation behavior and run only checker and Ruff checks because the full gate exceeds the session budget.
Next: extract related sdist and publish checks, then verify with the checker self-test and Ruff.
Refactored check_jobs by moving extra artifact and sdist validation to check_extra_jobs; job behavior stays covered by the existing 23 mutation cases.
Focused verification passed: Ruff for tools/check_wheels_workflow.py, checker, self-test, and git diff --check. Full gate was intentionally not run due to the session budget.
Final: the author post-check complexity finding is fixed and all focused checks pass.
