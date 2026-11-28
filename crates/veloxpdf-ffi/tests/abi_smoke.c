#include "veloxpdf.h"
#include <stdio.h>
#include <string.h>

int main(int argc, char **argv) {
    const uint8_t html[] = "<p>Smoke test from C</p>";
    VeloxPdfEngine *engine = NULL;
    VeloxPdfBuffer output = {0};
    VeloxPdfOptions options = {VELOXPDF_LETTER, VELOXPDF_LANDSCAPE, 12.0f, 0.0f, 0.0f};
    FILE *file;
    int status = 1;

    if (argc != 2 || veloxpdf_abi_version() != 1) {
        return 2;
    }
    if (veloxpdf_engine_create(&engine) != VELOXPDF_OK ||
        veloxpdf_render_html(engine, html, sizeof(html) - 1, &options, &output) != VELOXPDF_OK) {
        fprintf(stderr, "%s\n", veloxpdf_last_error());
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
    veloxpdf_buffer_free(&output);
    veloxpdf_engine_destroy(engine);
    return status;
}
