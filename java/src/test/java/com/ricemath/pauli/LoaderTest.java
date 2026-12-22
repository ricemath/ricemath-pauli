package com.ricemath.pauli;

/** Checks the jar loader in a fresh process with an unsupported platform. */
public final class LoaderTest {
    private LoaderTest() {
    }

    public static void main(String[] args) {
        try {
            Pauli.version();
            throw new AssertionError("unsupported platform loaded a library");
        } catch (UnsatisfiedLinkError e) {
            Support.check(e.getMessage().contains("unsupported-test-unknown-test"), e.getMessage());
            Support.check(e.getMessage().contains("ricemath.pauli.lib"), e.getMessage());
        }
        System.out.println("Java unsupported platform: PASS");
    }
}
