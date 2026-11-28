#include "rustpdf.h"
#include <stdio.h>
#include <string.h>

int main(int argc, char **argv) {
    const uint8_t html[] = "<p>Smoke test from C</p>";
    RustPdfEngine *engine = NULL;
    RustPdfBuffer output = {0};
    RustPdfOptions options = {RUSTPDF_LETTER, RUSTPDF_LANDSCAPE, 12.0f, 0.0f, 0.0f};
    FILE *file;
    int status = 1;

    if (argc != 2 || rustpdf_abi_version() != 1) {
        return 2;
    }
    if (rustpdf_engine_create(&engine) != RUSTPDF_OK ||
        rustpdf_render_html(engine, html, sizeof(html) - 1, &options, &output) != RUSTPDF_OK) {
        fprintf(stderr, "%s\n", rustpdf_last_error());
        goto cleanup;
    }
    if (output.len < 5 || memcmp(output.data, "%PDF-", 5) != 0) {
        goto cleanup;
    }
    file = fopen(argv[1], "wb");
    if (file != NULL) {
        size_t written = fwrite(output.data, 1, output.len, file);
        if (fclose(file) == 0 && written == output.len) {
            status = 0;
        }
    }

cleanup:
    rustpdf_buffer_free(&output);
    rustpdf_engine_destroy(engine);
    return status;
}
