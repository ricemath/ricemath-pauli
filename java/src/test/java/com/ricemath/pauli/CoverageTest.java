package com.ricemath.pauli;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Every function of the C header has a Java method or an entry in the exception list of java/README.md. */
public final class CoverageTest {
    private CoverageTest() {
    }

    static String camel(String name) {
        StringBuilder b = new StringBuilder();
        boolean up = false;
        for (char c : name.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                b.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return b.toString();
    }

    public static void main(String[] args) throws IOException {
        String header = Files.readString(Path.of("capi/include/ricemath_pauli.h"));
        String readme = Files.readString(Path.of("java/README.md"));
        Matcher exceptions = Pattern.compile("^Not in this language:(.*)$", Pattern.MULTILINE).matcher(readme);
        List<String> excluded = new ArrayList<>();
        while (exceptions.find()) {
            for (String s : exceptions.group(1).split(",")) {
                excluded.add(s.trim());
            }
        }
        List<String> methods = Arrays.stream(Pauli.class.getDeclaredMethods()).map(m -> m.getName()).toList();
        Matcher m = Pattern.compile("^(?:int32_t|const char \\*) rm_pauli_(\\w+)\\(", Pattern.MULTILINE).matcher(header);
        int count = 0;
        List<String> missing = new ArrayList<>();
        while (m.find()) {
            count++;
            String name = m.group(1);
            if (methods.contains(camel(name))) {
                continue;
            }
            boolean reason = excluded.contains(name) && readme.contains("- `" + name + "`:");
            if (!reason) {
                missing.add(name);
            }
        }
        Support.check(count > 50, "header functions found: " + count);
        Support.check(missing.isEmpty(), "no Java method and no reason in java/README.md: " + missing);
        System.out.println("coverage: " + count + " header functions, " + excluded.size() + " with a reason");
    }
}
