package com.ricemath.pauli;

import java.io.IOException;
import java.util.function.Supplier;

/** Errors: the C library rejects input and Java throws; the process goes on. */
public final class ErrorTest {
    private ErrorTest() {
    }

    private static PauliException expect(ErrorKind kind, Supplier<Object> f) {
        try {
            f.get();
        } catch (PauliException e) {
            Support.check(e.kind() == kind, "kind " + e.kind() + " but " + kind + " expected");
            return e;
        }
        throw new AssertionError("no exception, " + kind + " expected");
    }

    public static void main(String[] args) throws IOException, InterruptedException {
        expect(ErrorKind.PARSE, () -> Pauli.parsePauli("QQ"));
        PauliException size = expect(ErrorKind.SIZE_MISMATCH,
                () -> Pauli.product(Pauli.parsePauli("+XX"), Pauli.parsePauli("+X")));
        Support.check(!size.getMessage().isEmpty(), "message");
        PauliException range = expect(ErrorKind.INVALID_INPUT, () -> Pauli.applyH(Pauli.tableauIdentity(2), 5));
        Support.check(range.argumentPosition() == 1, "argument position " + range.argumentPosition());
        expect(ErrorKind.NOT_SYMPLECTIC, () -> Pauli.parseTableau("+X,+X"));
        PauliException nullRng = expect(ErrorKind.NULL_POINTER, () -> Pauli.randomClifford(2, null));
        Support.check(nullRng.argumentPosition() == 1, "null position");
        // An exception of a callback does not cross the C call: it is thrown again here.
        IllegalStateException boom = new IllegalStateException("boom");
        try {
            Pauli.randomClifford(3, () -> {
                throw boom;
            });
            throw new AssertionError("the callback exception was lost");
        } catch (IllegalStateException e) {
            Support.check(e == boom, "another exception");
        }
        Support.check(Pauli.randomPauli(4, () -> 0x9E3779B97F4A7C15L).n() == 4, "random pauli");
        Support.check(!Pauli.version().isEmpty(), "version");
        // The loader names the property and the file when no library can be found.
        String java = System.getProperty("java.home") + "/bin/java";
        ProcessBuilder pb = new ProcessBuilder(java, "--enable-native-access=ALL-UNNAMED", "-Dricemath.pauli.lib=/nonexistent/x",
                "-Djava.library.path=/nonexistent", "-cp", System.getProperty("java.class.path"),
                "com.ricemath.pauli.ErrorTest", "loader");
        pb.environment().remove("RICEMATH_PAULI_LIB");
        pb.environment().remove("LD_LIBRARY_PATH");
        pb.redirectErrorStream(true);
        Process p = pb.start();
        String output = new String(p.getInputStream().readAllBytes());
        p.waitFor();
        Support.check(output.contains("ricemath.pauli.lib") && output.contains(Native.fileName()), output);
        System.out.println("errors: ok");
    }

    static {
        // The child process asks for a call; it must fail with the loader message.
        if (System.getProperty("ricemath.pauli.lib", "").equals("/nonexistent/x")) {
            Pauli.version();
        }
    }
}
