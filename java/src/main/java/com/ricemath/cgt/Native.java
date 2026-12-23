package com.ricemath.cgt;

import java.io.IOException;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.concurrent.ConcurrentHashMap;

final class Native {
    private Native() { }
    static final Linker LINKER = Linker.nativeLinker();
    static final ValueLayout.OfLong U64 = ValueLayout.JAVA_LONG;
    static final ValueLayout.OfInt U32 = ValueLayout.JAVA_INT;
    static final ValueLayout.OfByte BYTE = ValueLayout.JAVA_BYTE;
    static final SymbolLookup LIB = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    // FFM access is intentional; callers enable native access when launching Java.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        // The records below mirror the 64-bit C ABI, including tail padding.
        if (ValueLayout.ADDRESS.byteSize() != 8
                || LINKER.canonicalLayouts().get("size_t").byteSize() != 8) {
            throw new UnsatisfiedLinkError("ricemath-cgt needs a 64-bit C ABI");
        }
        String filename = System.mapLibraryName("ricemath_cgt_capi");
        var failures = new ArrayList<Throwable>();
        for (String candidate : new String[]{System.getProperty("ricemath.cgt.lib"),
                System.getenv("RICEMATH_CGT_LIB")}) {
            if (candidate != null && !candidate.isBlank()) {
                try { return SymbolLookup.libraryLookup(Path.of(candidate), Arena.global()); }
                catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
            }
        }
        String platform = NativePlatform.name(System.getProperty("os.name"), System.getProperty("os.arch"));
        String resource = "/native/" + platform + "/" + filename;
        try (var in = Native.class.getResourceAsStream(resource)) {
            if (in != null) {
                Path directory = privateDirectory();
                Path copy = directory.resolve(filename);
                Arena lifetime = Arena.ofShared();
                try {
                    Files.copy(in, copy, StandardCopyOption.REPLACE_EXISTING);
                    SymbolLookup lookup = SymbolLookup.libraryLookup(copy, lifetime);
                    Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                        lifetime.close(); // Unload before deleting, including on Windows.
                        remove(copy, directory);
                    }, "ricemath-cgt-native-cleanup"));
                    return lookup;
                } catch (IOException | RuntimeException | UnsatisfiedLinkError e) {
                    lifetime.close();
                    remove(copy, directory);
                    throw e;
                }
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        for (String directory : System.getProperty("java.library.path", "").split(java.io.File.pathSeparator)) {
            if (directory.isBlank()) continue;
            try { return SymbolLookup.libraryLookup(Path.of(directory, filename), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        }
        try { return SymbolLookup.libraryLookup(filename, Arena.global()); }
        catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        var error = new UnsatisfiedLinkError("Cannot load " + filename + " for platform " + platform
            + " (jar resource " + resource + ")"
            + "; set -Dricemath.cgt.lib=/path/" + filename + " or RICEMATH_CGT_LIB");
        failures.forEach(error::addSuppressed);
        throw error;
    }

    private static Path privateDirectory() throws IOException {
        Path directory = Files.createTempDirectory("ricemath-cgt-");
        try {
            var posix = Files.getFileAttributeView(directory, java.nio.file.attribute.PosixFileAttributeView.class);
            if (posix != null) {
                posix.setPermissions(java.nio.file.attribute.PosixFilePermissions.fromString("rwx------"));
            } else {
                var acl = Files.getFileAttributeView(directory, java.nio.file.attribute.AclFileAttributeView.class);
                if (acl == null) throw new IOException("Cannot restrict native temporary directory permissions");
                var entry = java.nio.file.attribute.AclEntry.newBuilder()
                    .setType(java.nio.file.attribute.AclEntryType.ALLOW).setPrincipal(acl.getOwner())
                    .setPermissions(java.util.EnumSet.allOf(java.nio.file.attribute.AclEntryPermission.class))
                    .setFlags(java.nio.file.attribute.AclEntryFlag.FILE_INHERIT,
                        java.nio.file.attribute.AclEntryFlag.DIRECTORY_INHERIT).build();
                acl.setAcl(java.util.List.of(entry));
            }
            return directory;
        } catch (IOException | RuntimeException e) {
            Files.deleteIfExists(directory);
            throw e;
        }
    }

    private static void remove(Path copy, Path directory) {
        try {
            Files.deleteIfExists(copy);
            Files.deleteIfExists(directory);
        } catch (IOException e) {
            directory.toFile().deleteOnExit();
            copy.toFile().deleteOnExit();
        }
    }

    // FFM access is intentional; callers enable native access when launching Java.
    @SuppressWarnings("restricted")
    static Object invoke(String name, MemoryLayout result, Object... args) {
        var layouts = new MemoryLayout[args.length];
        for (int i = 0; i < args.length; i++) {
            layouts[i] = args[i] instanceof MemorySegment ? ValueLayout.ADDRESS
                : args[i] instanceof Long ? U64 : U32;
        }
        MethodHandle handle = HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
            LIB.find("rm_cgt_" + key).orElseThrow(() -> new UnsatisfiedLinkError(key)),
            FunctionDescriptor.of(result, layouts)));
        try { return handle.invokeWithArguments(args); }
        catch (RuntimeException | Error e) { throw e; }
        catch (Throwable e) { throw new AssertionError("Native invocation failed: " + name, e); }
    }

    static void call(Arena arena, String name, Object... args) {
        MemorySegment detail = arena.allocate(208, 8);
        Object[] actual = java.util.Arrays.copyOf(args, args.length + 1);
        actual[args.length] = detail;
        int status = (Integer) invoke(name, U32, actual);
        if (status != 0) throw new CgtException(status, detail);
    }

    static MemorySegment longs(Arena arena, long[] values) {
        MemorySegment memory = arena.allocate(Math.max(8, values.length * 8L), 8);
        MemorySegment.copy(values, 0, memory, U64, 0, values.length);
        return memory;
    }
    static MemorySegment ints(Arena arena, int[] values) {
        MemorySegment memory = arena.allocate(Math.max(4, values.length * 4L), 4);
        MemorySegment.copy(values, 0, memory, U32, 0, values.length);
        return memory;
    }
    static MemorySegment bytes(Arena arena, byte[] values) {
        MemorySegment memory = arena.allocate(Math.max(1, values.length), 1);
        MemorySegment.copy(values, 0, memory, BYTE, 0, values.length);
        return memory;
    }
    static MemorySegment text(Arena arena, String value) {
        if (value.indexOf('\0') >= 0) throw new IllegalArgumentException("Embedded NUL in code");
        return arena.allocateFrom(value);
    }
    static MemorySegment dyadic(Arena arena, Cgt.Dyadic value) {
        MemorySegment memory = arena.allocate(16, 8);
        if (value != null) {
            memory.set(U64, 0, value.num());
            memory.set(U32, 8, value.exp());
        }
        return memory;
    }
    static Cgt.Dyadic dyadic(MemorySegment memory, long offset) {
        return new Cgt.Dyadic(memory.get(U64, offset), memory.get(U32, offset + 8));
    }
    // FFM access is intentional; callers enable native access when launching Java.
    @SuppressWarnings("restricted")
    static String string(MemorySegment address) { return address.reinterpret(4096).getString(0); }
    static String textField(MemorySegment memory, long offset, int size) {
        byte[] bytes = memory.asSlice(offset, size).toArray(BYTE);
        int length = 0;
        while (length < bytes.length && bytes[length] != 0) length++;
        return new String(bytes, 0, length, java.nio.charset.StandardCharsets.UTF_8);
    }
}
