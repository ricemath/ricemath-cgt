package com.ricemath.cgt;

import java.nio.file.Files;
import java.nio.file.Path;
import javax.xml.parsers.DocumentBuilderFactory;
import org.w3c.dom.Element;

/** Offline Maven metadata and platform naming checks. */
public final class PackagingTest {
    private PackagingTest() { }

    private static String text(Element root, String name) {
        var nodes = root.getElementsByTagName(name);
        BindingTest.check(nodes.getLength() > 0, "Missing Maven field: " + name);
        String value = nodes.item(0).getTextContent().strip();
        BindingTest.check(!value.isEmpty(), "Empty Maven field: " + name);
        return value;
    }

    /** Check metadata and platform aliases.
     * @param args unused
     * @throws Exception on malformed metadata */
    public static void main(String[] args) throws Exception {
        var factory = DocumentBuilderFactory.newInstance();
        factory.setFeature("http://apache.org/xml/features/disallow-doctype-decl", true);
        Element pom = factory.newDocumentBuilder().parse("java/pom.xml").getDocumentElement();
        BindingTest.check(text(pom, "groupId").equals("com.ricemath"), "groupId");
        BindingTest.check(text(pom, "artifactId").equals("ricemath-cgt"), "artifactId");
        String version = Files.readString(Path.of("Cargo.toml")).lines()
            .filter(line -> line.startsWith("version = ")).findFirst().orElseThrow().split("\"")[1];
        BindingTest.check(text(pom, "version").equals(version), "Cargo/Maven version");
        for (String field : new String[]{"name", "description", "url", "developers", "scm", "connection", "tag"}) {
            text(pom, field);
        }
        BindingTest.check(text(pom, "url").equals("https://ricemath.com"), "Project URL");
        String licences = text(pom, "licenses");
        BindingTest.check(licences.contains("MIT") && licences.contains("Apache"), "Dual licence");
        BindingTest.check(pom.getElementsByTagName("dependency").getLength() == 0, "No dependency");
        String plugins = text(pom, "build");
        BindingTest.check(plugins.contains("maven-source-plugin") && plugins.contains("maven-javadoc-plugin"),
            "Source and Javadoc jars");
        BindingTest.check(NativePlatform.name("Linux", "amd64").equals("linux-x86_64"), "Linux alias");
        BindingTest.check(NativePlatform.name("Mac OS X", "arm64").equals("macos-aarch64"), "Mac alias");
        BindingTest.check(NativePlatform.name("Windows 11", "x86_64").equals("windows-x86_64"), "Windows alias");
        BindingTest.check(NativePlatform.name("Windows 11", "aarch64").equals("windows-aarch64"), "Windows ARM");
        BindingTest.check(NativePlatform.name("Windows 11", "arm64").equals("windows-aarch64"), "Windows ARM alias");
        BindingTest.check(NativePlatform.name("Linux", "aarch64").equals("linux-aarch64"), "ARM alias");
        BindingTest.check(NativePlatform.name("Darwin", "amd64").equals("macos-x86_64"), "Darwin alias");
        System.out.println("Java Maven metadata and platform aliases: PASS");
    }
}
