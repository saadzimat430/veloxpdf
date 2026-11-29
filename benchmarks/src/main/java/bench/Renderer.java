package bench;

import com.itextpdf.html2pdf.HtmlConverter;
import com.microsoft.playwright.*;
import com.openhtmltopdf.bidi.support.ICUBidiReorderer;
import com.openhtmltopdf.bidi.support.ICUBidiSplitter;
import com.openhtmltopdf.pdfboxout.PdfRendererBuilder;
import com.openhtmltopdf.util.XRLog;
import org.veloxpdf.*;
import java.io.ByteArrayOutputStream;

interface Renderer extends AutoCloseable {
    byte[] render(String html) throws Exception;
    default void close() {}

    static PdfEngine nativeWithFonts() {
        try {
            var assets = java.nio.file.Path.of("examples/assets");
            return PdfEngine.builder().addFont(assets.resolve("IBMPlexMono-Regular.ttf"))
                .addFont(assets.resolve("NotoSansArabic.ttf")).build();
        } catch (java.io.IOException e) { throw new java.io.UncheckedIOException(e); }
    }

    static Renderer open(String engine) {
        return switch (engine) {
            case "velox" -> new Renderer() {
                final PdfEngine nativeEngine = nativeWithFonts();
                final PdfOptions options = PdfOptions.builder().marginMm(15).build();
                public byte[] render(String html) { return nativeEngine.render(html, options); }
                public void close() { nativeEngine.close(); }
            };
            case "chromium" -> new Renderer() {
                final Playwright api = Playwright.create();
                final Browser browser = api.chromium().launch();
                final Page page = browser.newPage();
                public byte[] render(String html) {
                    page.setContent(html);
                    page.evaluate("() => document.fonts.ready.then(() => true)");
                    return page.pdf(new Page.PdfOptions().setPreferCSSPageSize(true).setPrintBackground(true));
                }
                public void close() { api.close(); }
            };
            case "openhtml" -> {
                XRLog.setLoggingEnabled(false);
                yield html -> {
                    var out = new ByteArrayOutputStream();
                    var b = new PdfRendererBuilder();
                    b.useUnicodeBidiSplitter(new ICUBidiSplitter.ICUBidiSplitterFactory());
                    b.useUnicodeBidiReorderer(new ICUBidiReorderer());
                    b.withHtmlContent(html, null).toStream(out).run();
                    return out.toByteArray();
                };
            }
            case "itext" -> html -> {
                var out = new ByteArrayOutputStream();
                HtmlConverter.convertToPdf(html, out);
                return out.toByteArray();
            };
            default -> throw new IllegalArgumentException(engine);
        };
    }
}
