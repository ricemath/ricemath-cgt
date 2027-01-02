step "Blood: native isolation, fresh tests and bit-exact replay"
require_tool blood
node tools/blood_gate_test.mjs
blood_tests=$(python3 -I tools/check_blood.py)
python3 -I tools/check_blood.py --prepare
python3 -I tools/check_blood.py --names
python3 -I tools/check_blood.py --script tools/gate.d/80-blood.sh
export CARGO_BUILD_JOBS=2
cargo run --offline --locked --quiet --example blood_table > target/blood/table.tsv
blood_root="$PWD/target/blood"
run_blood() {
    (cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood "$@")
}
run_blood check
blood_output=$(run_blood test 2>&1) || { printf '%s\n' "$blood_output"; fail "Blood tests failed"; }
printf '%s\n' "$blood_output"
python3 -I tools/check_blood.py --test-count "$blood_tests" <<< "$blood_output"
run_blood lint
run_blood build example.main -o "$blood_root/example"
(cd target/blood/work && "$blood_root/example") > "$blood_root/example.actual"
python3 -I tools/check_blood.py --example "$blood_root/example.actual"
run_blood build check.main -o "$blood_root/replay"
blood_output=$(cd target/blood/work && "$blood_root/replay" "$blood_root/table.tsv")
printf '%s\n' "$blood_output"
[[ "$blood_output" =~ ^compared\ lines:\ [1-9][0-9]*$ ]] || fail "Blood replay did not report a positive comparison count"
python3 -I tools/check_blood.py --mutate target/blood/table.tsv
for mutation in removed duplicate bit; do
    blood_status=0
    blood_output=$(cd target/blood/work && "$blood_root/replay" "$blood_root/$mutation.tsv" 2>&1) || blood_status=$?
    [ "$blood_status" -ne 0 ] || fail "Blood replay accepted $mutation mutation"
    [[ "$blood_output" == "ERROR: the Blood functions and the table"* || "$blood_output" == *$'\nERROR: the Blood functions and the table'* ]] || fail "Blood replay $mutation failed without the comparison diagnostic"
    printf 'Blood replay rejected %s mutation with the comparison diagnostic\n' "$mutation"
done
