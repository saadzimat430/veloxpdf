package org.veloxpdf;

import java.io.IOException;
import java.lang.foreign.MemorySegment;
import java.nio.ByteBuffer;
import java.nio.CharBuffer;
import java.nio.charset.CharacterCodingException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;
import java.util.concurrent.locks.ReentrantReadWriteLock;

/** Reusable native renderer. One engine may render documents concurrently. */
public final class PdfEngine implements AutoCloseable {
    private final NativeBindings bindings;
    private final ReentrantReadWriteLock lifecycle = new ReentrantReadWriteLock();
    private MemorySegment handle;

    private PdfEngine(List<byte[]> fonts, long maxInputBytes, long maxPages) {
        bindings = NativeBindings.load();
        handle = PlatformCalls.call(() -> bindings.create(fonts, maxInputBytes, maxPages));
    }

    /** Opens an engine with native defaults. */
    public static PdfEngine open() {
        return builder().build();
    }

    public static Builder builder() {
        return new Builder();
    }

    /** Renders HTML and returns a Java-owned copy of the PDF bytes. */
    public byte[] render(String html, PdfOptions options) {
        Objects.requireNonNull(html, "html");
        Objects.requireNonNull(options, "options");
        lifecycle.readLock().lock();
        try {
            MemorySegment engine = handle;
            if (engine.equals(MemorySegment.NULL)) {
                throw new IllegalStateException("PDF engine is closed");
            }
            ByteBuffer utf8 = encode(html);
            return PlatformCalls.call(() -> bindings.render(engine, utf8, options));
        } finally {
            lifecycle.readLock().unlock();
        }
    }

    private static ByteBuffer encode(String html) {
        try {
            return StandardCharsets.UTF_8.newEncoder().encode(CharBuffer.wrap(html));
        } catch (CharacterCodingException error) {
            throw new IllegalArgumentException("HTML contains an unpaired UTF-16 surrogate", error);
        }
    }

    /** Waits for active calls and releases the native engine. Closing twice is safe. */
    @Override
    public void close() {
        lifecycle.writeLock().lock();
        try {
            if (!handle.equals(MemorySegment.NULL)) {
                MemorySegment engine = handle;
                handle = MemorySegment.NULL;
                bindings.destroy(engine);
            }
        } finally {
            lifecycle.writeLock().unlock();
        }
    }

    /** Configures a new native engine. A builder is intended for use by one thread. */
    public static final class Builder {
        private final List<byte[]> fonts = new ArrayList<>();
        private long maxInputBytes;
        private long maxPages;

        private Builder() {}

        /** Registers a copy of the supplied font data before rendering. */
        public Builder addFont(byte[] font) {
            Objects.requireNonNull(font, "font");
            fonts.add(validateFont(font).clone());
            return this;
        }

        /** Reads a font from a path configured by the application. */
        public Builder addFont(Path path) throws IOException {
            fonts.add(validateFont(Files.readAllBytes(path)));
            return this;
        }

        private static byte[] validateFont(byte[] font) {
            if (font.length == 0) {
                throw new IllegalArgumentException("Font data must not be empty");
            }
            return font;
        }

        public Builder maxInputBytes(long bytes) {
            if (bytes <= 0) {
                throw new IllegalArgumentException("Maximum HTML size must be positive");
            }
            maxInputBytes = bytes;
            return this;
        }

        public Builder maxPages(long pages) {
            if (pages <= 0) {
                throw new IllegalArgumentException("Maximum page count must be positive");
            }
            maxPages = pages;
            return this;
        }

        public PdfEngine build() {
            return new PdfEngine(List.copyOf(fonts), maxInputBytes, maxPages);
        }
    }
}
