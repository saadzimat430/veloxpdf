package org.veloxpdf;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.ByteBuffer;
import java.nio.file.Path;
import java.util.List;
import java.util.Locale;

import static java.lang.foreign.ValueLayout.ADDRESS;
import static java.lang.foreign.ValueLayout.JAVA_BYTE;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;
import static java.lang.foreign.ValueLayout.JAVA_INT;

final class NativeBindings {
    private static final int ABI_VERSION = 1;
    private static final String LIBRARY_NAME = "veloxpdf_native";
    private static final int MAX_ERROR_BYTES = 64 * 1024;
    private static final long POINTER_BYTES = ADDRESS.byteSize();
    private static NativeBindings instance;

    private final ValueLayout.OfLong sizeT;
    private final MemoryLayout buffer;
    private final MemoryLayout config;
    private final MemoryLayout options = MemoryLayout.structLayout(
        JAVA_INT, JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT);

    private final MethodHandle engineCreate;
    private final MethodHandle engineDestroy;
    private final MethodHandle render;
    private final MethodHandle bufferFree;
    private final MethodHandle lastError;

    private NativeBindings(SymbolLookup symbols, Linker linker) throws Throwable {
        if (!(linker.canonicalLayouts().get("size_t") instanceof ValueLayout.OfLong layout)
                || layout.byteSize() != POINTER_BYTES) {
            throw new VeloxPdfException("veloxpdf requires a 64-bit C ABI", null);
        }
        sizeT = layout;
        buffer = MemoryLayout.structLayout(ADDRESS, sizeT);
        config = MemoryLayout.structLayout(ADDRESS, sizeT, sizeT, sizeT);

        MethodHandle version = bind(symbols, linker, "veloxpdf_abi_version",
            FunctionDescriptor.of(JAVA_INT));
        int actualVersion = (int) version.invokeExact();
        if (actualVersion != ABI_VERSION) {
            throw new VeloxPdfException("Incompatible veloxpdf native ABI " + actualVersion
                + ". Expected " + ABI_VERSION, null);
        }
        engineCreate = bind(symbols, linker, "veloxpdf_engine_create_ex",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));
        engineDestroy = bind(symbols, linker, "veloxpdf_engine_destroy",
            FunctionDescriptor.ofVoid(ADDRESS));
        render = bind(symbols, linker, "veloxpdf_render_html",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, sizeT, ADDRESS, ADDRESS));
        bufferFree = bind(symbols, linker, "veloxpdf_buffer_free",
            FunctionDescriptor.ofVoid(ADDRESS));
        lastError = bind(symbols, linker, "veloxpdf_last_error", FunctionDescriptor.of(ADDRESS));
    }

    static synchronized NativeBindings load() {
        if (instance == null) {
            instance = loadLibrary();
        }
        return instance;
    }

    private static NativeBindings loadLibrary() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        boolean x64 = arch.equals("amd64") || arch.equals("x86_64");
        boolean arm64 = arch.equals("aarch64") || arch.equals("arm64");
        boolean supported = (os.startsWith("windows") && x64)
            || ((os.startsWith("linux") || os.startsWith("mac")) && (x64 || arm64));
        if (!supported) {
            throw new VeloxPdfException("Unsupported veloxpdf platform " + os + " / " + arch, null);
        }

        String configuredPath = System.getProperty("veloxpdf.library");
        if (configuredPath == null || configuredPath.isBlank()) {
            configuredPath = System.getenv("VELOXPDF_LIBRARY");
        }
        try {
            Linker linker = Linker.nativeLinker();
            SymbolLookup symbols;
            if (configuredPath == null || configuredPath.isBlank()) {
                System.loadLibrary(LIBRARY_NAME);
                symbols = SymbolLookup.loaderLookup();
            } else {
                Path path = Path.of(configuredPath).toAbsolutePath();
                symbols = SymbolLookup.libraryLookup(path, Arena.global());
            }
            return new NativeBindings(symbols, linker);
        } catch (VeloxPdfException error) {
            throw error;
        } catch (Error error) {
            if (!(error instanceof LinkageError)) {
                throw error;
            }
            throw loadingFailure(configuredPath, error);
        } catch (Throwable error) {
            throw loadingFailure(configuredPath, error);
        }
    }

    private static VeloxPdfException loadingFailure(String path, Throwable cause) {
        String library = path == null || path.isBlank() ? System.mapLibraryName(LIBRARY_NAME) : path;
        return new VeloxPdfException("Unable to load " + library + ". Configure veloxpdf.library and "
            + "enable JVM native access for the veloxpdf module", cause);
    }

    private static MethodHandle bind(SymbolLookup symbols, Linker linker, String name,
                                     FunctionDescriptor signature) {
        return linker.downcallHandle(symbols.findOrThrow(name), signature);
    }

    MemorySegment create(List<byte[]> fonts, long maxInputBytes, long maxPages) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment nativeConfig = arena.allocate(config);
            MemorySegment nativeFonts = MemorySegment.NULL;
            if (!fonts.isEmpty()) {
                nativeFonts = arena.allocate(buffer, fonts.size());
                for (int i = 0; i < fonts.size(); i++) {
                    byte[] font = fonts.get(i);
                    MemorySegment fontData = arena.allocateFrom(JAVA_BYTE, font);
                    long offset = i * buffer.byteSize();
                    nativeFonts.set(ADDRESS, offset, fontData);
                    nativeFonts.set(sizeT, offset + POINTER_BYTES, font.length);
                }
            }
            nativeConfig.set(ADDRESS, 0, nativeFonts);
            nativeConfig.set(sizeT, POINTER_BYTES, fonts.size());
            nativeConfig.set(sizeT, POINTER_BYTES + sizeT.byteSize(), maxInputBytes);
            nativeConfig.set(sizeT, POINTER_BYTES + 2 * sizeT.byteSize(), maxPages);

            MemorySegment out = arena.allocate(ADDRESS);
            int status = (int) engineCreate.invokeExact(nativeConfig, out);
            check(status);
            MemorySegment engine = out.get(ADDRESS, 0);
            if (engine.equals(MemorySegment.NULL)) {
                throw new VeloxPdfException("Native engine creation returned an empty handle", null);
            }
            return engine;
        } catch (Throwable error) {
            throw invocationFailure("create the native engine", error);
        }
    }

    byte[] render(MemorySegment engine, ByteBuffer html, PdfOptions page) {
        try (Arena arena = Arena.ofConfined()) {
            long htmlLength = html.remaining();
            MemorySegment input = arena.allocate(Math.max(1, htmlLength));
            MemorySegment.copy(MemorySegment.ofBuffer(html), 0, input, 0, htmlLength);
            MemorySegment nativeOptions = arena.allocate(options);
            nativeOptions.set(JAVA_INT, 0, page.pageSize().abiValue);
            nativeOptions.set(JAVA_INT, 4, page.orientation().abiValue);
            nativeOptions.set(JAVA_FLOAT, 8, page.marginMm());
            nativeOptions.set(JAVA_FLOAT, 12, page.customWidthMm());
            nativeOptions.set(JAVA_FLOAT, 16, page.customHeightMm());

            MemorySegment output = arena.allocate(buffer);
            try {
                int status = (int) render.invokeExact(engine, input, htmlLength, nativeOptions, output);
                check(status);
                MemorySegment data = output.get(ADDRESS, 0);
                long length = output.get(sizeT, POINTER_BYTES);
                if (data.equals(MemorySegment.NULL) || length <= 0 || length > Integer.MAX_VALUE) {
                    throw new VeloxPdfException("Native PDF is empty or too large for a Java byte array", null);
                }
                return data.reinterpret(length).toArray(JAVA_BYTE);
            } finally {
                bufferFree.invokeExact(output);
            }
        } catch (Throwable error) {
            throw invocationFailure("render HTML", error);
        }
    }

    void destroy(MemorySegment engine) {
        try {
            engineDestroy.invokeExact(engine);
        } catch (Throwable error) {
            throw invocationFailure("free the native engine", error);
        }
    }

    private void check(int status) throws Throwable {
        if (status == 0) {
            return;
        }
        MemorySegment error = (MemorySegment) lastError.invokeExact();
        String message = "Native veloxpdf call failed";
        if (!error.equals(MemorySegment.NULL)) {
            try {
                String detail = error.reinterpret(MAX_ERROR_BYTES).getString(0);
                if (!detail.isBlank()) {
                    message = detail;
                }
            } catch (IndexOutOfBoundsException oversized) {
                message = "Native veloxpdf call failed with an oversized diagnostic";
            }
        }
        throw new VeloxPdfException(status, message);
    }

    private static VeloxPdfException invocationFailure(String operation, Throwable error) {
        if (error instanceof VeloxPdfException failure) {
            return failure;
        }
        if (error instanceof Error fatal) {
            throw fatal;
        }
        return new VeloxPdfException("Unable to " + operation, error);
    }
}
