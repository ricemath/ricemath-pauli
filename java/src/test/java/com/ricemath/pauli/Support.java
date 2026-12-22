package com.ricemath.pauli;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Helpers of the test programs: fixture reading and checks. */
final class Support {
    private Support() {
    }

    /** One table of a fixture file. */
    record Table(List<String> columns, List<String[]> rows) {
        String get(String[] row, String column) {
            return row[columns.indexOf(column)];
        }
    }

    static Table read(String name) {
        try {
            List<String> lines = Files.readAllLines(Path.of("tests/fixtures", name));
            List<String> data = lines.stream().filter(l -> !l.startsWith("#") && !l.isEmpty()).toList();
            List<String> columns = List.of(data.get(0).split("\t", -1));
            List<String[]> rows = new ArrayList<>();
            for (String l : data.subList(1, data.size())) {
                rows.add(l.split("\t", -1));
            }
            return new Table(columns, rows);
        } catch (IOException e) {
            throw new IllegalStateException(e);
        }
    }

    static void check(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }
}
