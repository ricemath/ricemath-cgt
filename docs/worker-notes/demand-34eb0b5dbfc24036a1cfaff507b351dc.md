I will inspect the workflow checker and its focused tests, then split the complex job check into small helpers.
I will preserve the existing validation behavior and run only checker and Ruff checks because the full gate exceeds the session budget.
Next: extract related sdist and publish checks, then verify with the checker self-test and Ruff.
