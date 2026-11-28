package org.veloxpdf;

/** Page orientation passed to the native renderer. */
public enum Orientation {
    PORTRAIT(0), LANDSCAPE(1);

    final int abiValue;

    Orientation(int abiValue) {
        this.abiValue = abiValue;
    }
}
