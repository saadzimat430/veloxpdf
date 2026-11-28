package org.veloxpdf;

import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;

class PdfOptionsTest {
    @Test
    void builderProducesImmutableOptions() {
        PdfOptions.Builder builder = PdfOptions.builder().customPageSizeMm(160, 120);
        PdfOptions custom = builder.orientation(Orientation.LANDSCAPE).marginMm(8).build();
        PdfOptions letter = builder.pageSize(PageSize.LETTER).build();

        assertEquals(PageSize.CUSTOM, custom.pageSize());
        assertEquals(Orientation.LANDSCAPE, custom.orientation());
        assertEquals(160, custom.customWidthMm());
        assertEquals(120, custom.customHeightMm());
        assertEquals(8, custom.marginMm());
        assertEquals(PageSize.LETTER, letter.pageSize());
        assertEquals(0, letter.customWidthMm());
    }

    @Test
    void rejectsInvalidOptionsBeforeNativeAccess() {
        assertThrows(IllegalArgumentException.class, () -> PdfOptions.builder().marginMm(Double.NaN).build());
        assertThrows(IllegalArgumentException.class, () -> PdfOptions.builder().customPageSizeMm(0, 120).build());
        assertThrows(IllegalArgumentException.class, () -> PdfOptions.builder().pageSize(PageSize.CUSTOM).build());
        assertThrows(IllegalArgumentException.class, () -> PdfEngine.builder().maxPages(0));
        assertThrows(IllegalArgumentException.class, () -> PdfEngine.builder().addFont(new byte[0]));
    }
}
