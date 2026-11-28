package org.veloxpdf;

import java.util.concurrent.ExecutionException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.function.Supplier;

final class PlatformCalls {
    private PlatformCalls() {}

    private static final class Workers {
        static final ExecutorService POOL = Executors.newFixedThreadPool(
            Runtime.getRuntime().availableProcessors(),
            Thread.ofPlatform().daemon().name("veloxpdf-ffi-", 0).factory());
    }

    static <T> T call(Supplier<T> operation) {
        if (!Thread.currentThread().isVirtual()) {
            return operation.get();
        }

        // The failure status and its diagnostic must be read on the same OS thread.
        Future<T> result = Workers.POOL.submit(operation::get);
        boolean interrupted = false;
        try {
            for (;;) {
                try {
                    return result.get();
                } catch (InterruptedException error) {
                    // Wait for native cleanup before letting the caller close the engine.
                    interrupted = true;
                } catch (ExecutionException error) {
                    Throwable cause = error.getCause();
                    if (cause instanceof RuntimeException failure) {
                        throw failure;
                    }
                    if (cause instanceof Error fatal) {
                        throw fatal;
                    }
                    throw new VeloxPdfException("Native veloxpdf worker failed", cause);
                }
            }
        } finally {
            if (interrupted) {
                Thread.currentThread().interrupt();
            }
        }
    }
}
