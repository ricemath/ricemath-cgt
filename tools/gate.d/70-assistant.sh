step "Assistant catalogue: examples, search questions and checker self-test"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
    RICEMATH_CGT_LIB="$PWD/target/release/libricemath_cgt_capi.so" \
    python3 tools/check_assistant.py pyrmathcgt --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
    RICEMATH_CGT_LIB="$PWD/target/release/libricemath_cgt_capi.so" \
    python3 tools/check_assistant.py pyrmathcgt
step "Assistant catalogue: installed wheel resource"
(
    cd target/wheel-run
    unset RICEMATH_CGT_LIB RICEMATH_CGT_PYO3 PYTHONPATH
    PYTHONDONTWRITEBYTECODE=1 "$OLDPWD/target/wheel-venv/bin/python" \
        -m pytest -q -p no:cacheprovider "$OLDPWD/python/tests/test_assistant.py"
)
