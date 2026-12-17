*> Constants of ricemath_pauli.h. Free-format source. COPY RMCONST in WORKING-STORAGE.
*> Status codes (kind; the full code is kind + 256 * (position + 1) for a named argument).
78 RM-OK                  VALUE 0.
78 RM-INVALID-INPUT       VALUE 1.
78 RM-SIZE-MISMATCH       VALUE 2.
78 RM-NOT-SYMPLECTIC      VALUE 3.
78 RM-PARSE               VALUE 4.
78 RM-BUFFER-TOO-SMALL    VALUE 5.
78 RM-NULL-POINTER        VALUE 6.
78 RM-PANIC               VALUE 7.
78 RM-UNKNOWN-ERROR       VALUE 8.
*> Pauli letters.
78 RM-LETTER-I            VALUE 0.
78 RM-LETTER-X            VALUE 1.
78 RM-LETTER-Y            VALUE 2.
78 RM-LETTER-Z            VALUE 3.
*> Gate kinds.
78 RM-GATE-H              VALUE 0.
78 RM-GATE-S              VALUE 1.
78 RM-GATE-S-DAG          VALUE 2.
78 RM-GATE-X              VALUE 3.
78 RM-GATE-Y              VALUE 4.
78 RM-GATE-Z              VALUE 5.
78 RM-GATE-CX             VALUE 6.
78 RM-GATE-CZ             VALUE 7.
78 RM-GATE-SWAP           VALUE 8.
78 RM-MAX-QUBITS          VALUE 16384.
*> Bits of RM-DET-SET.
78 RM-DETAIL-EXPECTED       VALUE 1.
78 RM-DETAIL-FOUND          VALUE 2.
78 RM-DETAIL-INDEX          VALUE 4.
78 RM-DETAIL-EXPECTED-VALUE VALUE 8.
78 RM-DETAIL-FOUND-VALUE    VALUE 16.
