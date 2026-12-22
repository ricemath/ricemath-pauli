package com.ricemath.pauli;

import java.util.ArrayList;
import java.util.List;
import java.util.function.Supplier;

/** Replays the fixtures of tests/fixtures. Run from the repository root. Values are exact text. */
public final class ReplayTest {
    private static int rows;
    private static final List<String> FAILED = new ArrayList<>();

    private ReplayTest() {
    }

    private static void row(String file, String[] cells, String expected, Supplier<String> f) {
        rows++;
        String got;
        try {
            got = f.get();
        } catch (PauliException e) {
            got = "ERROR";
        } catch (RuntimeException e) {
            got = "CRASH " + e;
        }
        if (!got.equals(expected)) {
            FAILED.add(file + " " + String.join(" | ", cells) + " => " + got);
        }
    }

    private static Gate gate(String text) {
        String[] w = text.split(" ");
        int kind = switch (w[0]) {
            case "H" -> Pauli.GATE_H;
            case "S" -> Pauli.GATE_S;
            case "SDG" -> Pauli.GATE_S_DAG;
            case "X" -> Pauli.GATE_X;
            case "Y" -> Pauli.GATE_Y;
            case "Z" -> Pauli.GATE_Z;
            case "CX" -> Pauli.GATE_CX;
            case "CZ" -> Pauli.GATE_CZ;
            case "SWAP" -> Pauli.GATE_SWAP;
            default -> throw new IllegalArgumentException(text);
        };
        return new Gate(kind, Long.parseLong(w[1]), w.length > 2 ? Long.parseLong(w[2]) : 0);
    }

    private static String qubits(long[] q) {
        if (q.length == 0) {
            return "-";
        }
        StringBuilder b = new StringBuilder();
        for (int i = 0; i < q.length; i++) {
            b.append(i == 0 ? "" : ",").append(q[i]);
        }
        return b.toString();
    }

    public static void main(String[] args) {
        Support.Table gates = Support.read("gates.tsv");
        for (String[] r : gates.rows()) {
            row("gates", r, gates.get(r, "o"), () -> {
                Tableau t = Pauli.parseTableau(gates.get(r, "tableau"));
                Gate g = gate(gates.get(r, "gate"));
                Tableau viaGate = Pauli.applyGate(t, g);
                Tableau viaCircuit = Pauli.applyCircuit(t, new Gate[] {g});
                Support.check(viaGate.equals(viaCircuit), "gate and circuit differ");
                return viaGate.toString();
            });
        }
        Support.Table paulis = Support.read("paulis.tsv");
        for (String[] r : paulis.rows()) {
            String f = paulis.get(r, "function");
            row("paulis", r, paulis.get(r, "o"), () -> {
                PauliString a = Pauli.parsePauli(paulis.get(r, "a"));
                String bt = paulis.get(r, "b");
                return switch (f) {
                    case "product" -> Pauli.product(a, Pauli.parsePauli(bt)).toString();
                    case "commutes" -> String.valueOf(Pauli.commutes(a, Pauli.parsePauli(bt)));
                    case "symplectic_inner_product" ->
                        String.valueOf(Pauli.symplecticInnerProduct(a, Pauli.parsePauli(bt)));
                    case "support" -> qubits(Pauli.support(a));
                    case "weight" -> String.valueOf(Pauli.weight(a));
                    default -> throw new IllegalArgumentException(f);
                };
            });
        }
        Support.Table ops = Support.read("ops.tsv");
        for (String[] r : ops.rows()) {
            String f = ops.get(r, "function");
            row("ops", r, ops.get(r, "o"), () -> {
                if (f.equals("conjugate")) {
                    return Pauli.conjugate(Pauli.parseTableau(ops.get(r, "a")), Pauli.parsePauli(ops.get(r, "b")))
                            .toString();
                }
                Tableau a = Pauli.parseTableau(ops.get(r, "a"));
                return switch (f) {
                    case "compose" -> Pauli.compose(a, Pauli.parseTableau(ops.get(r, "b"))).toString();
                    case "inverse" -> Pauli.inverse(a).toString();
                    default -> throw new IllegalArgumentException(f);
                };
            });
        }
        Support.Table sizes = Support.read("sizes.tsv");
        for (String[] r : sizes.rows()) {
            String f = sizes.get(r, "function");
            long n = Long.parseLong(sizes.get(r, "n"));
            row("sizes", r, sizes.get(r, "o"), () -> String.valueOf(switch (f) {
                case "words" -> Pauli.words(n);
                case "tableau_bits_len" -> Pauli.tableauBitsLen(n);
                case "tableau_signs_len" -> Pauli.tableauSignsLen(n);
                case "synthesis_bound" -> Pauli.synthesisBound(n);
                default -> throw new IllegalArgumentException(f);
            }));
        }
        Support.Table text = Support.read("text.tsv");
        for (String[] r : text.rows()) {
            String f = text.get(r, "function");
            row("text", r, text.get(r, "o"), () -> switch (f) {
                case "parse_pauli" -> Pauli.parsePauli(text.get(r, "input")).toString();
                case "parse_tableau" -> Pauli.parseTableau(text.get(r, "input")).toString();
                default -> throw new IllegalArgumentException(f);
            });
        }
        if (!FAILED.isEmpty()) {
            FAILED.stream().limit(20).forEach(System.err::println);
            throw new AssertionError("failed rows: " + FAILED.size() + " of " + rows);
        }
        System.out.println("replay: " + rows + " rows agree with the fixtures");
    }
}
