package org.veloxpdf;

/** Named stock sizes and custom page dimensions. */
public enum PageSize {
    A4(0), A3(1), A5(2), LETTER(3), LEGAL(4), CUSTOM(5);

    final int abiValue;

    PageSize(int abiValue) {
        this.abiValue = abiValue;
    }
}
