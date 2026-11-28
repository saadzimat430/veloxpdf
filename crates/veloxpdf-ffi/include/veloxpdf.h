#ifndef VELOXPDF_H_INCLUDED
#define VELOXPDF_H_INCLUDED

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct VeloxPdfEngine VeloxPdfEngine;

typedef struct VeloxPdfBuffer {
    uint8_t *data;
    size_t len;
} VeloxPdfBuffer;

typedef struct VeloxPdfFont {
    const uint8_t *data;
    size_t len;
} VeloxPdfFont;

typedef struct VeloxPdfEngineConfig {
    const VeloxPdfFont *fonts;
    size_t font_count;
    size_t max_input_bytes; /* Zero uses the native default. */
    size_t max_pages;       /* Zero uses the native default. */
} VeloxPdfEngineConfig;

/* Use fixed-width integer fields for cross-language ABI compatibility. */
enum VeloxPdfPageSize {
    VELOXPDF_A4 = 0,
    VELOXPDF_A3 = 1,
    VELOXPDF_A5 = 2,
    VELOXPDF_LETTER = 3,
    VELOXPDF_LEGAL = 4,
    VELOXPDF_CUSTOM = 5
};

enum VeloxPdfOrientation {
    VELOXPDF_PORTRAIT = 0,
    VELOXPDF_LANDSCAPE = 1
};

typedef struct VeloxPdfOptions {
    uint32_t page_size;
    uint32_t orientation;
    float margin_mm;
    float custom_width_mm;
    float custom_height_mm;
} VeloxPdfOptions;

enum VeloxPdfStatus {
    VELOXPDF_OK = 0,
    VELOXPDF_INVALID_ARGUMENT = 1,
    VELOXPDF_ENGINE_ERROR = 2,
    VELOXPDF_PANIC = 3
};

uint32_t veloxpdf_abi_version(void);

/* Writes a new owned handle on success or NULL on error. */
int32_t veloxpdf_engine_create(VeloxPdfEngine **out_engine);

/* NULL config uses all defaults. Font bytes are copied before the call returns.
 * fonts may be NULL with font_count zero. At most 256 fonts can be registered. */
int32_t veloxpdf_engine_create_ex(const VeloxPdfEngineConfig *config, VeloxPdfEngine **out_engine);

/* NULL is accepted. Call exactly once for each owned handle after all renders
 * with that handle have finished. */
void veloxpdf_engine_destroy(VeloxPdfEngine *engine);

/* html points to exactly html_len input bytes encoded as UTF-8. NULL html is
 * accepted with length zero. NULL options uses the native rendering defaults.
 * The same live handle may be used for concurrent renders, with distinct
 * out_pdf storage per call. After successful rendering, out_pdf owns the
 * returned bytes. On error the output record contains NULL and zero.
 * Release existing bytes with veloxpdf_buffer_free before using a record again.
 * Input and output storage must be disjoint and properly aligned. */
int32_t veloxpdf_render_html(const VeloxPdfEngine *engine, const uint8_t *html, size_t html_len,
                            const VeloxPdfOptions *options, VeloxPdfBuffer *out_pdf);

/* Releases the bytes and zeroes the record. NULL or a zeroed record is accepted.
 * Keep the data and length returned by veloxpdf_render_html intact for this call
 * and do not free an independently copied record. */
void veloxpdf_buffer_free(VeloxPdfBuffer *buffer);

/* Borrowed, NUL-terminated UTF-8 valid on the calling OS thread until its next
 * create or render call, or until the thread exits. Empty after success.
 * Copy the string if it must remain valid beyond that point. */
const char *veloxpdf_last_error(void);

#ifdef __cplusplus
}
#endif

#endif
