package com.ricemath.rounding;

import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Check native loading in separate JVMs, before any library is loaded. */
public final class LoaderTest {
    private LoaderTest() { }

    /** Run isolated loader checks or a child probe.
     * @param args optional child mode
     * @throws Exception if loading or a check fails
     */
    public static void main(String[] args) throws Exception {
        if (args.length != 0) {
            probe(args[0]);
            return;
        }
        String filename = System.mapLibraryName("ricemath_rounding_capi");
        Path library = Path.of("target/release", filename).toAbsolutePath();
        String classes = System.getProperty("java.class.path");
        run(classes, library.toString(), "missing-property-file", null, "missing");
        run(classes, "missing-environment-file", library.toString(), null, "ok");
        run(classes, library.toString(), null, null, "ok");
        run(classes, null, null, library.getParent().toString(), "ok");
        Path jar = Path.of("target/java-loader-resource.jar");
        try (JarOutputStream out = new JarOutputStream(Files.newOutputStream(jar))) {
            out.putNextEntry(new JarEntry("native/" + platform() + "/" + filename));
            Files.copy(library, out);
            out.closeEntry();
        }
        Path other = Path.of("target/java-loader-other.jar");
        try (JarOutputStream out = new JarOutputStream(Files.newOutputStream(other))) {
            out.putNextEntry(new JarEntry("native/plan9-riscv/" + filename));
            out.write(1);
            out.closeEntry();
        }
        run(classes + File.pathSeparator + other, "missing-environment-file", null,
                "missing-system-folder", "missing");
        String packed = classes + File.pathSeparator + jar;
        run(packed, null, null, "missing-system-folder", "ok");
        run(packed, "missing-environment-file", null, "missing-system-folder", "missing");
        System.out.println("Java PASS: loader property, environment, jar, system path, failure message");
    }

    private static String platform() {
        String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        String arch = System.getProperty("os.arch").toLowerCase(java.util.Locale.ROOT);
        return (os.contains("win") ? "windows" : os.contains("mac") ? "macos" : "linux")
                + "-" + (arch.equals("amd64") || arch.equals("x86_64") ? "x86_64" : "aarch64");
    }

    private static void probe(String mode) {
        try {
            long value = Rounding.divideRounded(5, 2, Rounding.Mode.HALF_EVEN);
            if (!mode.equals("ok") || value != 2) {
                throw new AssertionError("unexpected loader success");
            }
        } catch (UnsatisfiedLinkError error) {
            String message = error.getMessage();
            if (!mode.equals("missing") || !message.contains("ricemath.rounding.lib")
                    || !message.contains("platform " + platform())
                    || !message.contains(System.mapLibraryName("ricemath_rounding_capi"))) {
                throw error;
            }
        }
    }

    private static void run(String classes, String environment, String property,
            String systemPath, String mode) throws Exception {
        List<String> command = new ArrayList<>();
        command.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
        command.add("--enable-native-access=ALL-UNNAMED");
        if (property != null) {
            command.add("-Dricemath.rounding.lib=" + property);
        }
        if (systemPath != null) {
            command.add("-Djava.library.path=" + systemPath);
        }
        command.addAll(List.of("-cp", classes, LoaderTest.class.getName(), mode));
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_ROUNDING_LIB");
        builder.environment().remove("JAVA_TOOL_OPTIONS");
        builder.environment().remove("JDK_JAVA_OPTIONS");
        if (environment != null) {
            builder.environment().put("RICEMATH_ROUNDING_LIB", environment);
        }
        Process process = builder.start();
        if (!process.waitFor(8, TimeUnit.SECONDS)) {
            process.destroyForcibly();
            throw new AssertionError("loader probe timed out");
        }
        String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        if (process.exitValue() != 0) {
            throw new AssertionError("loader probe failed: " + output);
        }
    }
}
