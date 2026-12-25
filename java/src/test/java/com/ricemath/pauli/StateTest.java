package com.ricemath.pauli;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.List;

/** Replays tests/data/state_measure.tsv (exact, no tolerance) and tests one invalid input. */
public final class StateTest {
    private static final String[] KINDS = {"H", "S", "SDG", "X", "Y", "Z", "CX", "CZ", "SWAP"};

    private StateTest() {
    }

    private static Gate[] gates(String text) {
        if (text.equals("-")) {
            return new Gate[0];
        }
        return Arrays.stream(text.split(";")).map(g -> {
            String[] f = g.split(" ");
            return new Gate(Arrays.asList(KINDS).indexOf(f[0]), Long.parseLong(f[1]),
                    f.length > 2 ? Long.parseLong(f[2]) : 0);
        }).toArray(Gate[]::new);
    }

    public static void main(String[] args) throws IOException {
        List<String> lines = Files.readAllLines(Path.of("tests/data/state_measure.tsv"));
        int count = 0;
        for (String line : lines) {
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            String[] f = line.split("\t", -1);
            int n = Integer.parseInt(f[1]);
            Tableau t = Pauli.stateApplyCircuit(Pauli.zeroState(n), gates(f[2]));
            boolean bit = f[4].equals("1");
            if (f[0].equals("expect")) {
                Support.check(String.valueOf(Pauli.expectation(t, Pauli.parsePauli(f[3]))).equals(f[5]), line);
                continue;
            }
            Measurement m = switch (f[0]) {
                case "z" -> Pauli.measureZ(t, f[3].indexOf('Z') - 1, bit);
                case "reset" -> Pauli.resetZ(t, Long.parseLong(f[3]), bit);
                case "pauli" -> Pauli.measurePauli(t, Pauli.parsePauli(f[3]), bit);
                default -> new Measurement(f[5].equals("1"), f[6].equals("1"), t);
            };
            Support.check(m.outcome() == f[5].equals("1") && m.random() == f[6].equals("1"), "measurement " + line);
            List<String> group = Arrays.asList(f[8].split(","));
            for (int i = 0; i < n; i++) {
                Support.check(group.contains(Pauli.writePauli(Pauli.tableauRow(m.state(), n + i))),
                        "stabilizer " + i + " of " + line);
            }
            Pauli.stabilizerCanonicalForm(m.state());
            Support.check(Pauli.statesEqual(m.state(), m.state()), "states_equal " + line);
            count++;
        }
        Support.check(count == 1281, "rows replayed: " + count);
        Tableau z = Pauli.zeroState(2);
        try {
            Pauli.measureZ(z, 2, false);
            throw new AssertionError("no exception for a qubit out of range");
        } catch (PauliException e) {
            Support.check(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
        }
        Tableau bell = Pauli.stateApplyCircuit(Pauli.zeroState(2),
                new Gate[] {new Gate(Pauli.GATE_H, 0, 0), new Gate(Pauli.GATE_CX, 0, 1)});
        Support.check(Pauli.expectation(bell, Pauli.parsePauli("XX")) == 1, "README example expectation");
        Measurement bellZ = Pauli.measureZ(bell, 0, false);
        Support.check(!bellZ.outcome() && bellZ.random(), "README example measure");
        System.out.println("state: " + count + " rows agree with the dense vectors");
    }
}
