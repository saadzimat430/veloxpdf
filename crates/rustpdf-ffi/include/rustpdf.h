#ifndef RUSTPDF_H_INCLUDED
#define RUSTPDF_H_INCLUDED

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct RustPdfEngine RustPdfEngine;

typedef struct RustPdfBuffer {
    uint8_t *data;
    size_t len;
} RustPdfBuffer;

typedef struct RustPdfFont {
    const uint8_t *data;
    size_t len;
} RustPdfFont;

typedef struct RustPdfEngineConfig {
    const RustPdfFont *fonts;
    size_t font_count;
    size_t max_input_bytes; /* Zero uses the native default. */
    size_t max_pages;       /* Zero uses the native default. */
} RustPdfEngineConfig;

/* Use fixed-width integer fields for cross-language ABI compatibility. */
enum RustPdfPageSize {
    RUSTPDF_A4 = 0,
    RUSTPDF_A3 = 1,
    RUSTPDF_A5 = 2,
    RUSTPDF_LETTER = 3,
    RUSTPDF_LEGAL = 4,
    RUSTPDF_CUSTOM = 5
};

enum RustPdfOrientation {
    RUSTPDF_PORTRAIT = 0,
    RUSTPDF_LANDSCAPE = 1
};

typedef struct RustPdfOptions {
    uint32_t page_size;
    uint32_t orientation;
    float margin_mm;
    float custom_width_mm;
    float custom_height_mm;
} RustPdfOptions;

enum RustPdfStatus {
    RUSTPDF_OK = 0,
    RUSTPDF_INVALID_ARGUMENT = 1,
    RUSTPDF_ENGINE_ERROR = 2,
    RUSTPDF_PANIC = 3
};

uint32_t rustpdf_abi_version(void);

/* Writes a new owned handle on success or NULL on error. */
int32_t rustpdf_engine_create(RustPdfEngine **out_engine);

/* NULL config uses all defaults. Font bytes are copied before the call returns.
 * fonts may be NULL with font_count zero. At most 256 fonts can be registered. */
int32_t rustpdf_engine_create_ex(const RustPdfEngineConfig *config, RustPdfEngine **out_engine);

/* NULL is accepted. Call exactly once for each owned handle after all renders
 * with that handle have finished. */
void rustpdf_engine_destroy(RustPdfEngine *engine);

/* html points to exactly html_len input bytes encoded as UTF-8. NULL html is
 * accepted with length zero. NULL options uses the native rendering defaults.
 * The same live handle may be used for concurrent renders, with distinct
 * out_pdf storage per call. After successful rendering, out_pdf owns the
 * returned bytes. On error the output record contains NULL and zero.
 * Release existing bytes with rustpdf_buffer_free before using a record again.
 * Input and output storage must be disjoint and properly aligned. */
int32_t rustpdf_render_html(const RustPdfEngine *engine, const uint8_t *html, size_t html_len,
                           const RustPdfOptions *options, RustPdfBuffer *out_pdf);

/* Releases the bytes and zeroes the record. NULL or a zeroed record is accepted.
 * Keep the data and length returned by rustpdf_render_html intact for this call
 * and do not free an independently copied record. */
void rustpdf_buffer_free(RustPdfBuffer *buffer);

/* Borrowed, NUL-terminated UTF-8 valid on the calling OS thread until its next
 * create or render call, or until the thread exits. Empty after success.
 * Copy the string if it must remain valid beyond that point. */
const char *rustpdf_last_error(void);

#ifdef __cplusplus
}
#endif

#endif
