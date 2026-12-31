# Gate step: docs/assistant/ has an entry for each Python function, true examples and a word search that finds them.
step "assistant descriptions and search words"
export RICEMATH_PAULI_LIB="$PWD/target/release/libricemath_pauli_capi.so"
PYTHONPATH="$PWD/python" python3 tools/check_assistant.py pyrmathpauli --self-test
PYTHONPATH="$PWD/python" python3 tools/check_assistant.py pyrmathpauli
