package org.veloxpdf;

import java.io.Serial;

/** A native library loading, invocation or rendering failure. */
public final class VeloxPdfException extends RuntimeException {
    @Serial
    private static final long serialVersionUID = 1L;

    private final int status;

    VeloxPdfException(String message, Throwable cause) {
        super(message, cause);
        status = 0;
    }

    VeloxPdfException(int status, String message) {
        super(message);
        this.status = status;
    }

    /** Returns the native ABI status, or zero for a failure in the Java binding. */
    public int status() {
        return status;
    }
}
