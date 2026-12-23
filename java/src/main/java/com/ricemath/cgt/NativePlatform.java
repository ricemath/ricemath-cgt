package com.ricemath.cgt;

import java.util.Locale;

/** Names used by native resources in the jar. */
final class NativePlatform {
    private NativePlatform() { }

    static String name(String operatingSystem, String architecture) {
        String os = operatingSystem.toLowerCase(Locale.ROOT);
        if (os.equals("darwin") || os.startsWith("mac")) os = "macos";
        else if (os.startsWith("windows")) os = "windows";
        else if (os.startsWith("linux")) os = "linux";
        else os = os.replaceAll("[^a-z0-9]+", "-");
        String arch = architecture.toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch.replaceAll("[^a-z0-9_]+", "-");
        };
        return os + "-" + arch;
    }
}
