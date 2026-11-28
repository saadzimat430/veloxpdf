package org.veloxpdf;

import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Locale;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.condition.EnabledIfEnvironmentVariable;
import org.junit.jupiter.api.condition.EnabledIfSystemProperty;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

@EnabledIfSystemProperty(named = "veloxpdf.integration", matches = "true")
class NativeRenderingTest {
    private static final PdfOptions PAGE = PdfOptions.builder().build();

    @Test
    void rendersUtf8ThroughTheConvenienceApi() {
        byte[] bytes = VeloxPdf.builder()
            .html("<!doctype html><h1>Bonjour, été</h1><p>مرحبا بالعالم</p>")
            .pageSize(PageSize.A4).marginMm(20).generate();
        assertPdf(bytes);
    }

    @Test
    void releasesAnEngineAndRejectsSubsequentRendering() {
        PdfEngine engine = PdfEngine.open();
        engine.close();
        engine.close();
        assertThrows(IllegalStateException.class, () -> engine.render("<p>closed</p>", PAGE));
    }

    @Test
    void oneEngineCanServeConcurrentVirtualThreads() throws Exception {
        try (PdfEngine engine = PdfEngine.open(); var callers = Executors.newVirtualThreadPerTaskExecutor()) {
            ArrayList<Future<byte[]>> documents = new ArrayList<>();
            for (int i = 0; i < 8; i++) {
                String html = "<h1>Report %d</h1><p>One engine, many requests.</p>".formatted(i);
                documents.add(callers.submit(() -> engine.render(html, PAGE)));
            }
            for (Future<byte[]> document : documents) {
                assertPdf(document.get(30, TimeUnit.SECONDS));
            }
        }
    }

    @Test
    void turnsNativeLimitErrorsIntoJavaExceptionsOnVirtualThreads() throws Exception {
        try (var callers = Executors.newVirtualThreadPerTaskExecutor()) {
            Future<VeloxPdfException> requested = callers.submit(() -> {
                try (PdfEngine engine = PdfEngine.builder().maxInputBytes(32).maxPages(2).build()) {
                    assertThrows(IllegalArgumentException.class, () -> engine.render("\uD800", PAGE));
                    return assertThrows(VeloxPdfException.class,
                        () -> engine.render("<p>" + "é".repeat(20) + "</p>", PAGE));
                }
            });
            VeloxPdfException failure = requested.get(30, TimeUnit.SECONDS);
            assertEquals(2, failure.status());
            assertTrue(failure.getMessage().contains("32-byte limit"), failure.getMessage());
        }
    }

    @Test
    void enforcesTheNativePageLimit() {
        try (PdfEngine engine = PdfEngine.builder().maxPages(1).build()) {
            VeloxPdfException failure = assertThrows(VeloxPdfException.class,
                () -> engine.render("<p>Financial report line.</p>".repeat(250), PAGE));
            assertEquals(2, failure.status());
            assertTrue(failure.getMessage().toLowerCase(Locale.ROOT).contains("page"), failure.getMessage());
        }
    }

    @Test
    @EnabledIfEnvironmentVariable(named = "VELOXPDF_TEST_FONT", matches = ".+")
    void registersAnExplicitFont() throws Exception {
        Path font = Path.of(System.getenv("VELOXPDF_TEST_FONT"));
        try (PdfEngine engine = PdfEngine.builder().addFont(font).build()) {
            assertPdf(engine.render("<p>Explicit font loaded.</p>", PAGE));
        }
    }

    private static void assertPdf(byte[] bytes) {
        assertTrue(bytes.length > 100);
        assertEquals("%PDF-", new String(bytes, 0, 5, StandardCharsets.US_ASCII));
        assertTrue(new String(bytes, bytes.length - 20, 20, StandardCharsets.US_ASCII)
            .stripTrailing().endsWith("%%EOF"));
    }
}
