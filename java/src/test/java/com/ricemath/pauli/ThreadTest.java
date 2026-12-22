package com.ricemath.pauli;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicReference;

/** Four threads call the library at the same time and get the same results. */
public final class ThreadTest {
    private ThreadTest() {
    }

    public static void main(String[] args) throws InterruptedException {
        String want = Pauli.conjugate(Pauli.applyCx(Pauli.applyH(Pauli.tableauIdentity(3), 0), 0, 1),
                Pauli.parsePauli("+ZZX")).toString();
        AtomicReference<Throwable> failure = new AtomicReference<>();
        List<Thread> threads = new ArrayList<>();
        for (int i = 0; i < 4; i++) {
            Thread t = new Thread(() -> {
                try {
                    for (int k = 0; k < 500; k++) {
                        Tableau c = Pauli.applyCx(Pauli.applyH(Pauli.tableauIdentity(3), 0), 0, 1);
                        String got = Pauli.conjugate(c, Pauli.parsePauli("+ZZX")).toString();
                        Support.check(got.equals(want), got);
                    }
                } catch (Throwable e) {
                    failure.compareAndSet(null, e);
                }
            });
            threads.add(t);
            t.start();
        }
        for (Thread t : threads) {
            t.join();
        }
        Support.check(failure.get() == null, String.valueOf(failure.get()));
        System.out.println("threads: 4 threads agree");
    }
}
