package com.ricemath.pauli;

import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.PosixFilePermissions;

/** Checks the jar loader in a fresh process with an unsupported platform. */
public final class LoaderTest {
    private LoaderTest() {
    }

    public static void main(String[] args) throws Exception {
        if (args.length > 0 && args[0].equals("missing")) {
            expectMissing();
            return;
        }
        if (args.length > 0) {
            Support.check(!Pauli.version().isEmpty(), "bundled library loaded");
            Path root = Path.of(System.getProperty("java.io.tmpdir"));
            try (var folders = Files.list(root)) {
                Path folder = folders.findFirst().orElseThrow();
                Support.check(Files.isRegularFile(folder.resolve(Native.fileName())), "extracted native file");
                if (Files.getFileStore(folder).supportsFileAttributeView("posix")) {
                    Support.check(Files.getPosixFilePermissions(folder).equals(
                            PosixFilePermissions.fromString("rwx------")), "private native folder");
                }
            }
            return; // The shutdown hook must unload and remove the extracted library.
        }
        Path root = Files.createTempDirectory("pauli-loader-test-");
        try {
            ProcessBuilder child = new ProcessBuilder(System.getProperty("java.home") + "/bin/java",
                    "--enable-native-access=ALL-UNNAMED", "-Djava.io.tmpdir=" + root,
                    "-Djava.library.path=", "-cp", System.getProperty("java.class.path"),
                    LoaderTest.class.getName(), "extract");
            child.redirectErrorStream(true);
            Process process = child.start();
            String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
            Support.check(process.waitFor() == 0, output);
            try (var remaining = Files.list(root)) {
                Support.check(remaining.findAny().isEmpty(), "native folder remains after process exit");
            }
        } finally {
            Files.delete(root);
        }
        System.out.println("Java jar extraction and cleanup: PASS");
        Process missing = new ProcessBuilder(System.getProperty("java.home") + "/bin/java",
                "--enable-native-access=ALL-UNNAMED", "-Dos.name=unsupported-test", "-Dos.arch=unknown-test",
                "-Djava.library.path=", "-cp", System.getProperty("java.class.path"),
                LoaderTest.class.getName(), "missing").redirectErrorStream(true).start();
        String missingOutput = new String(missing.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        Support.check(missing.waitFor() == 0, missingOutput);
        Native.fileName();
        String originalOs = System.getProperty("os.name");
        String originalArch = System.getProperty("os.arch");
        for (String os : new String[] {"Linux", "Mac OS X", "Windows 11"}) {
            System.setProperty("os.name", os);
            String normalized = os.equals("Linux") ? "linux" : os.equals("Mac OS X") ? "macos" : "windows";
            for (String arch : new String[] {"amd64", "x86_64", "arm64", "aarch64"}) {
                System.setProperty("os.arch", arch);
                String expected = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64" : "aarch64";
                Support.check(Native.platform().equals(normalized + "-" + expected), "platform normalization");
            }
        }
        System.setProperty("os.name", originalOs);
        System.setProperty("os.arch", originalArch);
        System.setProperty("os.name", "unsupported-test");
        System.setProperty("os.arch", "unknown-test");
        expectMissing();
        System.out.println("Java unsupported platform: PASS");
    }

    private static void expectMissing() {
        try {
            Pauli.version();
            throw new AssertionError("unsupported platform loaded a library");
        } catch (UnsatisfiedLinkError e) {
            Support.check(e.getMessage().contains("unsupported-test-unknown-test"), e.getMessage());
            Support.check(e.getMessage().contains("ricemath.pauli.lib"), e.getMessage());
        }
    }
}
