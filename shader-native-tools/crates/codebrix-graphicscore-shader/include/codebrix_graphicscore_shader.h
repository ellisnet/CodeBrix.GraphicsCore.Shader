/* Copyright (c) 2026 Jeremy Ellis and contributors
 *
 * The C interface of libcodebrix_graphicscore_shader: SPIR-V shader modules in, WGSL text out.
 *
 * The interface only grows. A function, a status or an option bit that has been published keeps
 * its name, number and meaning; the options struct starts with its own size so that members can be
 * added at its end.
 *
 * Every function may be called from any thread, several at once; a result belongs to whoever
 * holds it and is not used from two threads while one of them frees it. No function ends the
 * process or unwinds: a fault inside the translator comes back as CBSHADER_STATUS_INTERNAL_ERROR.
 */
#ifndef CODEBRIX_GRAPHICSCORE_SHADER_H
#define CODEBRIX_GRAPHICSCORE_SHADER_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* cbshader_abi_version(): major version in the upper 16 bits, minor in the lower 16. */
#define CBSHADER_ABI_MAJOR 1
#define CBSHADER_ABI_MINOR 1

/* cbshader_result_status() */
#define CBSHADER_STATUS_OK                0 /* the WGSL is there */
#define CBSHADER_STATUS_INVALID_INPUT     1 /* not a well-formed SPIR-V module */
#define CBSHADER_STATUS_UNSUPPORTED       2 /* uses something the translator cannot translate */
#define CBSHADER_STATUS_INTERNAL_ERROR    3 /* a fault in the translator (a caught panic) */
#define CBSHADER_STATUS_TOO_LARGE         4 /* over a limit on input, output or memory */
#define CBSHADER_STATUS_VALIDATION_FAILED 5 /* read, but refused by the validator: wrong, or
                                               using a feature that was not declared */
#define CBSHADER_STATUS_INVALID_ARGUMENT  6 /* the call itself is wrong */

/* cbshader_options.flags */
#define CBSHADER_FLAG_SKIP_VALIDATION            0x1u /* only the checks the writer needs */
#define CBSHADER_FLAG_ADJUST_COORDINATE_SPACE    0x2u /* negate the Y of every position */
#define CBSHADER_FLAG_DERIVATIVE_UNIFORMITY_OFF  0x4u /* start the WGSL with
                                                 "diagnostic(off, derivative_uniformity);" */
#define CBSHADER_FLAG_ALLOW_LOSSES               0x8u /* see below */
#define CBSHADER_FLAG_UNIFORM_STANDARD_LAYOUT   0x10u /* since 1.1: the WGSL is for an
                                                 implementation with the language feature
                                                 uniform_buffer_standard_layout, so arrays and
                                                 structures in uniform buffers need not lie at
                                                 multiples of 16 bytes */

/* Some things the translator passes over although the WGSL then means something else: a block
 * whose member offsets or array strides are not the ones WGSL gives it, an array of blocks, image
 * operands and barrier scopes it does not know, early fragment tests, OpSMod. A module with one
 * of them comes back as CBSHADER_STATUS_UNSUPPORTED with a message that names it. With
 * CBSHADER_FLAG_ALLOW_LOSSES it is translated all the same and they are warnings. */

/* cbshader_options.features: what the WebGPU device can do beyond the core of WebGPU. A shader
 * that needs a feature not declared here fails validation. */
#define CBSHADER_FEATURE_SHADER_F16              0x01u
#define CBSHADER_FEATURE_CLIP_DISTANCES          0x02u
#define CBSHADER_FEATURE_DUAL_SOURCE_BLENDING    0x04u
#define CBSHADER_FEATURE_PRIMITIVE_INDEX         0x08u
#define CBSHADER_FEATURE_SUBGROUPS               0x10u
#define CBSHADER_FEATURE_NORM16_STORAGE_TEXTURES 0x20u /* WebGPU's texture-formats-tier1 */

/* All zero, except for the size, means the defaults; so does a null pointer to it. */
typedef struct cbshader_options {
    uint32_t struct_size;      /* sizeof(cbshader_options) */
    uint32_t flags;            /* CBSHADER_FLAG_... */
    uint32_t features;         /* CBSHADER_FEATURE_... */
    uint32_t max_input_words;  /* 0 = 524288 (2 MiB); at most 4194304 (16 MiB) */
    uint64_t max_output_bytes; /* 0 = 64 MiB; at most 512 MiB */
} cbshader_options;

typedef struct cbshader_result cbshader_result;

uint32_t cbshader_abi_version(void);

/* The version of naga in the library, for example "29.0.3"; zero-terminated, never freed. */
const char *cbshader_naga_version(void);

/* Translates a module of word_count words in the byte order of this machine. Never returns null;
 * the result is freed with cbshader_result_free(). */
cbshader_result *cbshader_translate(const uint32_t *words, size_t word_count,
                                    const cbshader_options *options);

uint32_t cbshader_result_status(const cbshader_result *result);

/* Texts: UTF-8 without a terminating zero, their length in bytes in *length, valid until the
 * result is freed. The WGSL is empty unless the status is OK; the message is empty if it is. */
const uint8_t *cbshader_result_wgsl(const cbshader_result *result, size_t *length);
const uint8_t *cbshader_result_message(const cbshader_result *result, size_t *length);

/* What the translator warned about, one warning to a line, whatever the status. After a success
 * these name parts of the module that were passed over, such as an unknown decoration. */
const uint8_t *cbshader_result_warnings(const cbshader_result *result, size_t *length);

void cbshader_result_free(cbshader_result *result);

#ifdef __cplusplus
}
#endif

#endif
