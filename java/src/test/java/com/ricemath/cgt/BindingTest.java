package com.ricemath.cgt;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Set;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.regex.Pattern;
import java.util.stream.Collectors;

/** Coverage, error, example and concurrent-call checks. */
public final class BindingTest {
    private BindingTest() { }

    static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    /** Run the binding checks.
     * @param args unused
     * @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        Set<String> methods = Arrays.stream(Cgt.class.getMethods())
            .map(m -> m.getName()).collect(Collectors.toSet());
        var declarations = Pattern.compile("\\b(rm_cgt_[a-z0-9_]+)\\(")
            .matcher(Files.readString(Path.of("capi/include/ricemath_cgt.h")));
        String page = Files.readString(Path.of("java/README.md"));
        int count = 0;
        while (declarations.find()) {
            String c = declarations.group(1);
            String[] words = c.substring(7).split("_");
            var name = new StringBuilder(words[0]);
            for (int i = 1; i < words.length; i++) {
                name.append(Character.toUpperCase(words[i].charAt(0))).append(words[i].substring(1));
            }
            check(methods.contains(name.toString()), "Missing Java method: " + c);
            check(page.contains("### " + name), "Missing user documentation: " + c);
            count++;
        }
        check(count > 0, "No header functions found");
        check(!Cgt.version().isBlank(), "Empty version");
        check(Cgt.errorKind(257) == CgtException.Kind.INVALID_INPUT, "Status category");
        check(Cgt.errorKindName(257).equals("invalid_input"), "Status name");
        check(Cgt.errorKind(9999) == CgtException.Kind.UNKNOWN_ERROR, "Unknown category");
        var move = Cgt.nimWinningMove(new long[]{3, 4, 5});
        check(move.found() && move.heap() == 0 && move.size() == 1, "README move");
        try {
            Cgt.nimInverse(0);
            throw new AssertionError("Expected an error");
        } catch (CgtException e) {
            check(e.kind() == CgtException.Kind.INVALID_INPUT, "Error kind");
            check(e.code() == 257 && e.field().equals("a"), "Error detail");
            check(e.reason().equals("the nimber 0 has no inverse"), "Error reason");
            check(e.getMessage().contains("INVALID_INPUT") && e.getMessage().contains("a"), "Message");
        }
        check(Cgt.nimProduct(2, 2) == 3, "Process continues after error");
        try (var pool = Executors.newFixedThreadPool(4)) {
            Callable<Void> worker = () -> {
                for (int i = 0; i < 100; i++) {
                    check(Cgt.nimProduct(-1, 1) == -1, "Unsigned bits in concurrent call");
                    try { Cgt.nimInverse(0); }
                    catch (CgtException e) { check(e.field().equals("a"), "Thread error detail"); }
                }
                return null;
            };
            for (var future : pool.invokeAll(java.util.List.of(worker, worker, worker, worker))) future.get();
        }
        System.out.println("Java coverage, errors, example and 4 threads: PASS (" + count + " exports)");
    }
}
