package org.veloxpdf;

import java.util.Objects;

/** Convenience entry point for rendering a single document. */
public final class VeloxPdf {
    private VeloxPdf() {}

    public static Builder builder() {
        return new Builder();
    }

    /** Configures a single document and opens a temporary native engine for it. */
    public static final class Builder {
        private final PdfOptions.Builder options = PdfOptions.builder();
        private String html;

        private Builder() {}

        public Builder html(String html) {
            this.html = Objects.requireNonNull(html, "html");
            return this;
        }

        public Builder pageSize(PageSize size) {
            options.pageSize(size);
            return this;
        }

        public Builder orientation(Orientation orientation) {
            options.orientation(orientation);
            return this;
        }

        public Builder marginMm(double marginMm) {
            options.marginMm(marginMm);
            return this;
        }

        public Builder customPageSizeMm(double widthMm, double heightMm) {
            options.customPageSizeMm(widthMm, heightMm);
            return this;
        }

        public byte[] generate() {
            String document = Objects.requireNonNull(html, "html");
            PdfOptions settings = options.build();
            try (PdfEngine engine = PdfEngine.open()) {
                return engine.render(document, settings);
            }
        }
    }
}
