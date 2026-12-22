package com.ricemath.pauli;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.OptionalDouble;
import java.util.OptionalLong;
import java.util.concurrent.ConcurrentHashMap;
import java.util.function.LongSupplier;

/** The calls into the C library. Each call uses its own confined arena. */
final class Native {
    static final String PROPERTY = "ricemath.pauli.lib";
    static final String ENVIRONMENT = "RICEMATH_PAULI_LIB";
    private static final long DETAIL_SIZE = 208;
    private static final Linker LINKER = Linker.nativeLinker();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static volatile SymbolLookup lookup;

    private Native() {
    }

    /** Returns the expected file name of the library on this system. */
    static String fileName() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        if (os.contains("win")) {
            return "ricemath_pauli_capi.dll";
        }
        return os.contains("mac") ? "libricemath_pauli_capi.dylib" : "libricemath_pauli_capi.so";
    }

    private static SymbolLookup lookup() {
        SymbolLookup found = lookup;
        if (found == null) {
            synchronized (Native.class) {
                if (lookup == null) {
                    lookup = load();
                }
                found = lookup;
            }
        }
        return found;
    }

    private static SymbolLookup load() {
        List<String> tried = new ArrayList<>();
        String property = System.getProperty(PROPERTY);
        if (property != null && !property.isEmpty()) {
            SymbolLookup l = tryPath(Path.of(property), tried);
            if (l != null) {
                return l;
            }
        }
        String variable = System.getenv(ENVIRONMENT);
        if (variable != null && !variable.isEmpty()) {
            SymbolLookup l = tryPath(Path.of(variable), tried);
            if (l != null) {
                return l;
            }
        }
        String platform = platform();
        String resource = "/native/" + platform + "/" + fileName();
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in != null) {
                Path folder = Files.createTempDirectory("ricemath-pauli-");
                Path library = folder.resolve(fileName());
                Arena arena = Arena.ofShared();
                try {
                    Files.copy(in, library);
                    SymbolLookup packed = SymbolLookup.libraryLookup(library, arena);
                    Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                        arena.close(); // Release the Windows DLL before deleting it.
                        cleanup(library, folder);
                    }, "ricemath-pauli-cleanup"));
                    return packed;
                } catch (IOException | IllegalArgumentException | IllegalStateException e) {
                    arena.close();
                    cleanup(library, folder);
                    tried.add(resource + ": " + e.getMessage());
                }
            } else {
                tried.add("jar has no " + resource);
            }
        } catch (IOException e) {
            tried.add("packed library: " + e.getMessage());
        }
        try {
            return SymbolLookup.libraryLookup(fileName(), Arena.global());
        } catch (IllegalArgumentException e) {
            tried.add("system library path: " + e.getMessage());
        }
        throw new UnsatisfiedLinkError("cannot load the library for " + platform + ": " + fileName() + ". Set the system property "
                + PROPERTY + " or the environment variable " + ENVIRONMENT + " to the file " + fileName()
                + ". Tried: " + tried);
    }

    /** Returns the normalized jar resource platform. */
    static String platform() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        os = os.startsWith("windows") ? "windows" : os.startsWith("mac") ? "macos"
                : os.equals("linux") ? "linux" : os;
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    private static void cleanup(Path library, Path folder) {
        try {
            Files.deleteIfExists(library);
            Files.deleteIfExists(folder);
        } catch (IOException e) {
            // A security policy may prevent deletion; retry when the VM exits.
            folder.toFile().deleteOnExit();
            library.toFile().deleteOnExit();
        }
    }

    private static SymbolLookup tryPath(Path path, List<String> tried) {
        try {
            return SymbolLookup.libraryLookup(path, Arena.global());
        } catch (IllegalArgumentException e) {
            tried.add(path + ": " + e.getMessage());
            return null;
        }
    }

    private static MemoryLayout layout(char c) {
        return switch (c) {
            case 'p' -> ValueLayout.ADDRESS;
            case 'z' -> ValueLayout.JAVA_LONG;
            case 'i' -> ValueLayout.JAVA_INT;
            default -> throw new IllegalArgumentException("signature " + c);
        };
    }

    private static MethodHandle handle(String fn, String sig) {
        return HANDLES.computeIfAbsent(fn, name -> {
            MemoryLayout[] args = new MemoryLayout[sig.length() + 1];
            for (int i = 0; i < sig.length(); i++) {
                args[i] = layout(sig.charAt(i));
            }
            args[sig.length()] = ValueLayout.ADDRESS;
            MemorySegment symbol = lookup().find(name).orElseThrow(() -> new UnsatisfiedLinkError("no symbol " + name));
            return LINKER.downcallHandle(symbol, FunctionDescriptor.of(ValueLayout.JAVA_INT, args));
        });
    }

    /**
     * Calls a status function. The error detail is the last argument and is added here.
     *
     * @param arena the arena of the call
     * @param fn the C function name
     * @param sig one letter for each argument: p pointer, z size_t, i int32
     * @param args the arguments
     */
    static void call(Arena arena, String fn, String sig, Object... args) {
        MethodHandle h = handle(fn, sig);
        MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
        Object[] all = new Object[args.length + 1];
        System.arraycopy(args, 0, all, 0, args.length);
        all[args.length] = detail;
        int code;
        try {
            code = (int) h.invokeWithArguments(all);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
        if (code != 0) {
            throw exception(code, detail);
        }
    }

    private static PauliException exception(int code, MemorySegment d) {
        int set = d.get(ValueLayout.JAVA_INT, 4);
        return new PauliException(ErrorKind.ofCode(code), (code >> 8) - 1, d.getString(48), d.getString(80),
                (set & 1) != 0 ? OptionalLong.of(d.get(ValueLayout.JAVA_LONG, 8)) : OptionalLong.empty(),
                (set & 2) != 0 ? OptionalLong.of(d.get(ValueLayout.JAVA_LONG, 16)) : OptionalLong.empty(),
                (set & 4) != 0 ? OptionalLong.of(d.get(ValueLayout.JAVA_LONG, 24)) : OptionalLong.empty(),
                (set & 8) != 0 ? OptionalDouble.of(d.get(ValueLayout.JAVA_DOUBLE, 32)) : OptionalDouble.empty(),
                (set & 16) != 0 ? OptionalDouble.of(d.get(ValueLayout.JAVA_DOUBLE, 40)) : OptionalDouble.empty());
    }

    /** Returns the version text of the library. */
    static String version() {
        try {
            MemorySegment symbol = lookup().find("rm_pauli_version").orElseThrow();
            MethodHandle h = LINKER.downcallHandle(symbol, FunctionDescriptor.of(ValueLayout.ADDRESS));
            return ((MemorySegment) h.invokeExact()).reinterpret(256).getString(0);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }

    static long words(long n) {
        return (n + 63) / 64;
    }

    private static MemorySegment wordSegment(Arena a, long[] values, long capacity) {
        MemorySegment s = a.allocate(8 * Math.max(1, Math.max(capacity, values.length)), 8);
        MemorySegment.copy(values, 0, s, ValueLayout.JAVA_LONG, 0, values.length);
        return s;
    }

    private static long[] read(MemorySegment s, long count) {
        long[] out = new long[(int) count];
        MemorySegment.copy(s, ValueLayout.JAVA_LONG, 0, out, 0, out.length);
        return out;
    }

    /** A Pauli string in native memory. */
    static final class Str {
        final MemorySegment seg;
        private final MemorySegment x;
        private final MemorySegment z;

        Str(Arena a, int n, long[] xs, long[] zs, int phase, long capacity) {
            long cap = Math.max(capacity, words(n));
            x = wordSegment(a, xs, cap);
            z = wordSegment(a, zs, cap);
            seg = a.allocate(32, 8);
            seg.set(ValueLayout.JAVA_LONG, 0, n);
            seg.set(ValueLayout.ADDRESS, 8, x);
            seg.set(ValueLayout.ADDRESS, 16, z);
            seg.set(ValueLayout.JAVA_INT, 24, phase);
        }

        static Str of(Arena a, PauliString p) {
            return new Str(a, p.n(), p.x(), p.z(), p.phase(), 0);
        }

        static Str empty(Arena a, int n) {
            return new Str(a, n, new long[0], new long[0], 0, 0);
        }

        PauliString get() {
            int n = (int) seg.get(ValueLayout.JAVA_LONG, 0);
            long w = words(n);
            return new PauliString(n, read(x, w), read(z, w), seg.get(ValueLayout.JAVA_INT, 24));
        }
    }

    /** A tableau in native memory. */
    static final class Tab {
        final MemorySegment seg;
        private final MemorySegment bits;
        private final MemorySegment signs;

        Tab(Arena a, int n, long[] bs, long[] ss) {
            this(a, n, bs, ss, 4L * n * words(n), words(2L * n));
        }

        Tab(Arena a, int n, long[] bs, long[] ss, long bitsLen, long signsLen) {
            bits = wordSegment(a, bs, bitsLen);
            signs = wordSegment(a, ss, signsLen);
            seg = a.allocate(24, 8);
            seg.set(ValueLayout.JAVA_LONG, 0, n);
            seg.set(ValueLayout.ADDRESS, 8, bits);
            seg.set(ValueLayout.ADDRESS, 16, signs);
        }

        static Tab of(Arena a, Tableau t) {
            return new Tab(a, t.n(), t.bits(), t.signs());
        }

        static Tab empty(Arena a, int n) {
            return new Tab(a, n, new long[0], new long[0]);
        }

        Tableau get() {
            int n = (int) seg.get(ValueLayout.JAVA_LONG, 0);
            return new Tableau(n, read(bits, 4L * n * words(n)), read(signs, words(2L * n)));
        }
    }

    static MemorySegment gates(Arena a, Gate[] g, long capacity) {
        MemorySegment s = a.allocate(24 * Math.max(1, Math.max(capacity, g.length)), 8);
        for (int i = 0; i < g.length; i++) {
            s.set(ValueLayout.JAVA_INT, 24L * i, g[i].kind());
            s.set(ValueLayout.JAVA_LONG, 24L * i + 8, g[i].a());
            s.set(ValueLayout.JAVA_LONG, 24L * i + 16, g[i].b());
        }
        return s;
    }

    static Gate[] readGates(MemorySegment s, long count) {
        Gate[] out = new Gate[(int) count];
        for (int i = 0; i < out.length; i++) {
            out[i] = new Gate(s.get(ValueLayout.JAVA_INT, 24L * i), s.get(ValueLayout.JAVA_LONG, 24L * i + 8),
                    s.get(ValueLayout.JAVA_LONG, 24L * i + 16));
        }
        return out;
    }

    /** A random source for the C callback. A Java exception is kept and thrown after the C call returns. */
    static final class Rng {
        private final LongSupplier source;
        private Throwable failure;
        final MemorySegment stub;

        Rng(Arena a, LongSupplier source) {
            this.source = source;
            if (source == null) {
                stub = MemorySegment.NULL;
                return;
            }
            try {
                MethodHandle h = MethodHandles.lookup()
                        .findVirtual(Rng.class, "next", MethodType.methodType(long.class, MemorySegment.class))
                        .bindTo(this);
                stub = LINKER.upcallStub(h, FunctionDescriptor.of(ValueLayout.JAVA_LONG, ValueLayout.ADDRESS), a);
            } catch (ReflectiveOperationException e) {
                throw new IllegalStateException(e);
            }
        }

        @SuppressWarnings("unused")
        private long next(MemorySegment context) {
            if (failure != null) {
                return 0;
            }
            try {
                return source.getAsLong();
            } catch (Throwable e) {
                failure = e;
                return 0;
            }
        }

        /** Throws the exception of the callback, if there was one. */
        void rethrow() {
            if (failure instanceof RuntimeException e) {
                throw e;
            }
            if (failure instanceof Error e) {
                throw e;
            }
            if (failure != null) {
                throw new IllegalStateException(failure);
            }
        }
    }

    static MemorySegment bytes(Arena a, String s) {
        byte[] b = s.getBytes(StandardCharsets.UTF_8);
        MemorySegment seg = a.allocate(Math.max(1, b.length));
        MemorySegment.copy(b, 0, seg, ValueLayout.JAVA_BYTE, 0, b.length);
        return seg;
    }
}
