package com.ricemath.cgt;

/** Small fresh-JVM probe for loader selection and failure messages. */
public final class LoaderTest {
    private LoaderTest() { }
    /** Probe the loader.
     * @param args success or failure
     */
    public static void main(String[] args) {
        if (args[0].equals("success")) {
            BindingTest.check(!Cgt.version().isBlank(), "Version");
            System.out.println("Java loader: PASS");
            return;
        }
        try {
            Cgt.version();
            throw new AssertionError("Missing library was loaded");
        } catch (UnsatisfiedLinkError e) {
            BindingTest.check(e.getMessage().contains("ricemath.cgt.lib")
                && e.getMessage().contains(System.mapLibraryName("ricemath_cgt_capi"))
                && e.getMessage().contains(NativePlatform.name(System.getProperty("os.name"),
                    System.getProperty("os.arch"))), "Loader diagnostic");
            System.out.println("Java missing-library diagnostic: PASS");
        }
    }
}
