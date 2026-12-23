package com.ricemath.cgt;

import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.PosixFileAttributeView;
import java.nio.file.attribute.PosixFilePermissions;

/** Probes extraction permissions and cleanup across a JVM shutdown. */
public final class ExtractionTest {
    private ExtractionTest() { }

    /** Run parent or child probe.
     * @param args empty for parent, child for the isolated JVM
     * @throws Exception on process or file failure */
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            BindingTest.check(!Cgt.version().isBlank(), "Packaged native version");
            try (var paths = Files.list(Path.of(System.getProperty("java.io.tmpdir")))) {
                var directories = paths.toList();
                BindingTest.check(directories.size() == 1, "One private extraction directory");
                var directory = directories.getFirst();
                var view = Files.getFileAttributeView(directory, PosixFileAttributeView.class);
                if (view != null) {
                    BindingTest.check(view.readAttributes().permissions().equals(
                        PosixFilePermissions.fromString("rwx------")), "Private directory mode");
                }
                BindingTest.check(Files.isRegularFile(directory.resolve(
                    System.mapLibraryName("ricemath_cgt_capi"))), "Native file inside private directory");
            }
            return;
        }
        Path temporary = Files.createTempDirectory("cgt-extraction-test-");
        try {
            String executable = Path.of(System.getProperty("java.home"), "bin", "java").toString();
            var builder = new ProcessBuilder(executable, "--enable-native-access=ALL-UNNAMED",
                "-Djava.io.tmpdir=" + temporary, "-cp", System.getProperty("java.class.path"),
                ExtractionTest.class.getName(), "child");
            for (String key : new String[]{"RICEMATH_CGT_LIB", "JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS",
                    "_JAVA_OPTIONS", "LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH"}) builder.environment().remove(key);
            var process = builder.inheritIO().start();
            boolean completed = process.waitFor(20, java.util.concurrent.TimeUnit.SECONDS);
            if (!completed) process.destroyForcibly();
            BindingTest.check(completed && process.exitValue() == 0, "Packaged native child process");
            try (var paths = Files.list(temporary)) {
                BindingTest.check(paths.findAny().isEmpty(), "Native directory removed after JVM exit");
            }
        } finally {
            Files.delete(temporary);
        }
        System.out.println("Java private extraction and shutdown cleanup: PASS");
    }
}
