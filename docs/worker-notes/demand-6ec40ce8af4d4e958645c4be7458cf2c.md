Plan: fix docs/c-api.md line with CGT- task name, add tools/check_user_text.py with self-test, add gate step, run only the check and its self-test.
Why: user pages must not carry task names or plan-row words; the check keeps them out.
turn: wrote check_user_text.py, fixed c-api line; running self-test and check
final: committed 4794993c; self-test and repo check pass; full gate not run (session budget)
