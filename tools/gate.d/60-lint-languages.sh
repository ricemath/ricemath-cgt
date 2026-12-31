step "Lint of the languages other than Rust and Python"
sh tools/lint.sh --all
step "Lint script: selection, finding and missing tool"
sh tools/lint_selftest.sh
step "check_tools: a missing tool stops the gate and is named"
bash tools/check_tools_selftest.sh
