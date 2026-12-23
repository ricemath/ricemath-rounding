package com.ricemath.rounding;

import java.io.IOException;
import java.io.InputStream;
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
import java.util.HashMap;
import java.util.Map;

// FFM calls use header-matched layouts and buffers owned by a confined call arena.
@SuppressWarnings("restricted")
final class NativeLibrary {
    static final ValueLayout SIZE = (ValueLayout) Linker.nativeLinker().canonicalLayouts().get("size_t");
    private static final Map<String, MethodHandle> HANDLES = handles();

    private NativeLibrary() { }

    /** Platform name of the jar folder: os and arch, such as linux-x86_64. */
    static String platform() {
        String os = System.getProperty("os.name", "").toLowerCase(java.util.Locale.ROOT);
        String arch = System.getProperty("os.arch", "").toLowerCase(java.util.Locale.ROOT);
        String name = os.contains("win") ? "windows" : os.contains("mac") || os.contains("darwin") ? "macos"
                : os.contains("linux") ? "linux" : os.replaceAll("[^a-z0-9]", "");
        String cpu = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64"
                : arch.equals("aarch64") || arch.equals("arm64") ? "aarch64" : arch.replaceAll("[^a-z0-9_]", "");
        return name + "-" + cpu;
    }

    private static SymbolLookup load() {
        String filename = System.mapLibraryName("ricemath_rounding_capi");
        String selected = System.getProperty("ricemath.rounding.lib");
        if (selected == null || selected.isBlank()) {
            selected = System.getenv("RICEMATH_ROUNDING_LIB");
        }
        try {
            if (selected != null && !selected.isBlank()) {
                return SymbolLookup.libraryLookup(Path.of(selected).toAbsolutePath(), Arena.global());
            }
            String resource = "/native/" + platform() + "/" + filename;
            try (InputStream input = NativeLibrary.class.getResourceAsStream(resource)) {
                if (input != null) {
                    Path folder = Files.createTempDirectory("ricemath-rounding-");
                    Path file = folder.resolve(filename);
                    folder.toFile().deleteOnExit();
                    file.toFile().deleteOnExit();
                    Files.copy(input, file, StandardCopyOption.REPLACE_EXISTING);
                    return SymbolLookup.libraryLookup(file, Arena.global());
                }
            }
            for (String folder : System.getProperty("java.library.path", "").split(
                    java.util.regex.Pattern.quote(java.io.File.pathSeparator))) {
                Path file = Path.of(folder).resolve(filename).toAbsolutePath();
                if (Files.isRegularFile(file)) {
                    return SymbolLookup.libraryLookup(file, Arena.global());
                }
            }
            return SymbolLookup.libraryLookup(filename, Arena.global());
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError e) {
            UnsatisfiedLinkError failure = new UnsatisfiedLinkError("Cannot load " + filename
                    + " for platform " + platform() + " (not in the jar under native/" + platform()
                    + "/); set -Dricemath.rounding.lib=/path/to/" + filename
                    + " or RICEMATH_ROUNDING_LIB. " + e.getMessage());
            failure.initCause(e);
            throw failure;
        }
    }

    private static Map<String, MethodHandle> handles() {
        SymbolLookup library = load();
        Map<String, MethodHandle> result = new HashMap<>();
        for (boolean single : new boolean[] {false, true}) {
            MemoryLayout floating = single ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE;
            String suffix = single ? "_f32" : "";
            for (String name : new String[] {"round_decimals", "round_significant", "round_to_multiple"}) {
                add(result, library, name + suffix, floating,
                        name.equals("round_to_multiple") ? floating : ValueLayout.JAVA_INT,
                        ValueLayout.JAVA_INT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS);
            }
            for (String name : new String[] {"write_fixed", "write_scientific"}) {
                add(result, library, name + suffix, floating, ValueLayout.JAVA_INT,
                        ValueLayout.JAVA_INT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS,
                        SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS);
            }
        }
        add(result, library, "divide_rounded", ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG,
                ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS);
        return Map.copyOf(result);
    }

    private static void add(Map<String, MethodHandle> result, SymbolLookup library,
            String name, MemoryLayout... arguments) {
        result.put(name, Linker.nativeLinker().downcallHandle(
                library.find("rm_rounding_" + name).orElseThrow(
                        () -> new UnsatisfiedLinkError("Missing C export: rm_rounding_" + name)),
                FunctionDescriptor.of(ValueLayout.JAVA_INT, arguments)));
    }

    static void call(String name, MemorySegment detail, Object... arguments) {
        int status;
        try {
            status = (int) HANDLES.get(name).invokeWithArguments(arguments);
        } catch (Throwable e) {
            if (e instanceof Error error) {
                throw error;
            }
            throw new RoundingException(RoundingException.Kind.INTERNAL, name, e.toString());
        }
        if (status != 0) {
            int kind = detail.get(ValueLayout.JAVA_INT, 0);
            RoundingException.Kind value = switch (kind) {
                case 1 -> RoundingException.Kind.INPUT;
                case 2 -> RoundingException.Kind.LENGTH;
                case 3 -> RoundingException.Kind.OVERFLOW;
                case 4 -> RoundingException.Kind.NULL;
                default -> RoundingException.Kind.INTERNAL;
            };
            throw new RoundingException(value, detail.asSlice(4, 32).getString(0),
                    detail.asSlice(36, 80).getString(0));
        }
    }

    static Object size(long value) {
        if (SIZE.byteSize() == 4) {
            return Integer.valueOf(Math.toIntExact(value));
        }
        return Long.valueOf(value);
    }

    static long size(MemorySegment value) {
        if (SIZE.byteSize() == 4) {
            return Integer.toUnsignedLong(value.get(ValueLayout.JAVA_INT, 0));
        }
        return value.get(ValueLayout.JAVA_LONG, 0);
    }
}
