package org.veloxpdf;

import java.util.Objects;

/** Immutable page settings. All measurements are in millimetres. */
public record PdfOptions(PageSize pageSize, Orientation orientation, float marginMm,
                         float customWidthMm, float customHeightMm) {
    public PdfOptions {
        Objects.requireNonNull(pageSize, "pageSize");
        Objects.requireNonNull(orientation, "orientation");
        if (!Float.isFinite(marginMm) || marginMm < 0) {
            throw new IllegalArgumentException("Page margin must be finite and nonnegative");
        }
        if (pageSize == PageSize.CUSTOM) {
            positiveDimension(customWidthMm);
            positiveDimension(customHeightMm);
        } else if (customWidthMm != 0 || customHeightMm != 0) {
            throw new IllegalArgumentException("Custom dimensions require a custom page size");
        }
    }

    public static Builder builder() {
        return new Builder();
    }

    private static void positiveDimension(float dimension) {
        if (!Float.isFinite(dimension) || dimension <= 0) {
            throw new IllegalArgumentException("Custom page dimensions must be finite and positive");
        }
    }

    /** Builds immutable options. A builder is intended for use by one thread. */
    public static final class Builder {
        private PageSize pageSize = PageSize.A4;
        private Orientation orientation = Orientation.PORTRAIT;
        private float marginMm = 20;
        private float customWidthMm;
        private float customHeightMm;

        private Builder() {}

        public Builder pageSize(PageSize pageSize) {
            this.pageSize = Objects.requireNonNull(pageSize, "pageSize");
            customWidthMm = 0;
            customHeightMm = 0;
            return this;
        }

        public Builder orientation(Orientation orientation) {
            this.orientation = Objects.requireNonNull(orientation, "orientation");
            return this;
        }

        public Builder marginMm(double marginMm) {
            this.marginMm = (float) marginMm;
            return this;
        }

        public Builder customPageSizeMm(double widthMm, double heightMm) {
            pageSize = PageSize.CUSTOM;
            customWidthMm = (float) widthMm;
            customHeightMm = (float) heightMm;
            return this;
        }

        public PdfOptions build() {
            return new PdfOptions(pageSize, orientation, marginMm, customWidthMm, customHeightMm);
        }
    }
}
