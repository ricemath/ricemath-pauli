# Gate step: each language has each function of the C header, and the C library exports the header names.
step "language function parity"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_pauli_capi.so
