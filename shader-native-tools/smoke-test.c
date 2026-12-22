/* Copyright (c) 2026 Jeremy Ellis and contributors
 *
 * Loads the finished native library by its path, as an application does, and calls every function
 * of its C interface. The build scripts of every platform compile and run it against the very file
 * that is shipped:
 *
 *     smoke-test <full path of the library>
 *
 * It prints the WGSL it got, then "SMOKE TEST PASSED", and ends with 0; or it says what is wrong
 * and ends with 1. The expected WGSL below is naga's output: it can change when naga is bumped.
 */
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "crates/codebrix-graphicscore-shader/include/codebrix_graphicscore_shader.h"

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
typedef HMODULE library_handle;
static library_handle open_library(const char *path) { return LoadLibraryA(path); }
static void *find_symbol(library_handle library, const char *name) {
    return (void *)GetProcAddress(library, name);
}
static void print_load_error(void) {
    fprintf(stderr, "LoadLibrary failed: error %lu\n", GetLastError());
}
#else
#include <dlfcn.h>
typedef void *library_handle;
static library_handle open_library(const char *path) { return dlopen(path, RTLD_NOW | RTLD_LOCAL); }
static void *find_symbol(library_handle library, const char *name) { return dlsym(library, name); }
static void print_load_error(void) { fprintf(stderr, "dlopen failed: %s\n", dlerror()); }
#endif

/* A fragment shader with a uniform block, a sampled texture, a branch and a loop. */
static const uint32_t shader[] = {
    0x07230203, 0x00010000, 0x00000000, 0x00000038, 0x00000000, 0x00020011, 0x00000001, 0x0003000e,
    0x00000000, 0x00000001, 0x0006000f, 0x00000004, 0x00000008, 0x6e69616d, 0x00000000, 0x00000007,
    0x00030010, 0x00000008, 0x00000007, 0x00040047, 0x00000007, 0x0000001e, 0x00000000, 0x00040047,
    0x0000001d, 0x00000006, 0x00000010, 0x00030047, 0x0000001e, 0x00000002, 0x00050048, 0x0000001e,
    0x00000000, 0x00000023, 0x00000000, 0x00040047, 0x00000020, 0x00000022, 0x00000000, 0x00040047,
    0x00000020, 0x00000021, 0x00000000, 0x00040047, 0x00000023, 0x00000022, 0x00000000, 0x00040047,
    0x00000023, 0x00000021, 0x00000001, 0x00040047, 0x00000025, 0x00000022, 0x00000000, 0x00040047,
    0x00000025, 0x00000021, 0x00000002, 0x00020013, 0x00000001, 0x00030021, 0x00000002, 0x00000001,
    0x00030016, 0x00000003, 0x00000020, 0x00040017, 0x00000004, 0x00000003, 0x00000004, 0x00040015,
    0x00000005, 0x00000020, 0x00000000, 0x00040020, 0x00000006, 0x00000003, 0x00000004, 0x0004003b,
    0x00000006, 0x00000007, 0x00000003, 0x0004002b, 0x00000003, 0x00000009, 0x3f800000, 0x0007002c,
    0x00000004, 0x0000000a, 0x00000009, 0x00000009, 0x00000009, 0x00000009, 0x00020014, 0x00000015,
    0x00040017, 0x00000016, 0x00000003, 0x00000002, 0x00090019, 0x00000017, 0x00000003, 0x00000001,
    0x00000000, 0x00000000, 0x00000000, 0x00000001, 0x00000000, 0x0002001a, 0x00000018, 0x0003001b,
    0x00000019, 0x00000017, 0x0004002b, 0x00000005, 0x0000001a, 0x00000000, 0x0004002b, 0x00000005,
    0x0000001b, 0x00000004, 0x0004002b, 0x00000005, 0x0000001c, 0x00000008, 0x0004001c, 0x0000001d,
    0x00000004, 0x0000001c, 0x0003001e, 0x0000001e, 0x0000001d, 0x00040020, 0x0000001f, 0x00000002,
    0x0000001e, 0x0004003b, 0x0000001f, 0x00000020, 0x00000002, 0x00040020, 0x00000021, 0x00000002,
    0x00000004, 0x00040020, 0x00000022, 0x00000000, 0x00000017, 0x0004003b, 0x00000022, 0x00000023,
    0x00000000, 0x00040020, 0x00000024, 0x00000000, 0x00000018, 0x0004003b, 0x00000024, 0x00000025,
    0x00000000, 0x0004002b, 0x00000003, 0x00000026, 0x3f000000, 0x0005002c, 0x00000016, 0x00000027,
    0x00000026, 0x00000026, 0x00050036, 0x00000001, 0x00000008, 0x00000000, 0x00000002, 0x000200f8,
    0x00000014, 0x000200f9, 0x00000028, 0x000200f8, 0x00000028, 0x0004003d, 0x00000017, 0x00000029,
    0x00000023, 0x0004003d, 0x00000018, 0x0000002a, 0x00000025, 0x00050056, 0x00000019, 0x0000002b,
    0x00000029, 0x0000002a, 0x00050057, 0x00000004, 0x0000002c, 0x0000002b, 0x00000027, 0x0003003e,
    0x00000007, 0x0000002c, 0x000200f9, 0x0000002d, 0x000200f8, 0x0000002d, 0x000700f5, 0x00000005,
    0x00000031, 0x0000001a, 0x00000028, 0x00000032, 0x0000002f, 0x000500b0, 0x00000015, 0x00000033,
    0x00000031, 0x0000001b, 0x000400f6, 0x00000030, 0x0000002f, 0x00000000, 0x000400fa, 0x00000033,
    0x0000002e, 0x00000030, 0x000200f8, 0x0000002e, 0x00060041, 0x00000021, 0x00000034, 0x00000020,
    0x0000001a, 0x00000031, 0x0004003d, 0x00000004, 0x00000035, 0x00000034, 0x0004003d, 0x00000004,
    0x00000036, 0x00000007, 0x00050081, 0x00000004, 0x00000037, 0x00000036, 0x00000035, 0x0003003e,
    0x00000007, 0x00000037, 0x000200f9, 0x0000002f, 0x000200f8, 0x0000002f, 0x00050080, 0x00000005,
    0x00000032, 0x00000031, 0x0000001b, 0x000200f9, 0x0000002d, 0x000200f8, 0x00000030, 0x000100fd,
    0x00010038,
};

static const char expected_wgsl[] =
    "struct type_9 {\n"
    "    member: array<vec4<f32>, 8>,\n"
    "}\n"
    "\n"
    "var<private> global: vec4<f32>;\n"
    "@group(0) @binding(0) \n"
    "var<uniform> global_1: type_9;\n"
    "@group(0) @binding(1) \n"
    "var global_2: texture_2d<f32>;\n"
    "@group(0) @binding(2) \n"
    "var global_3: sampler;\n"
    "\n"
    "fn function_() {\n"
    "    var phi_49_: u32;\n"
    "\n"
    "    let _e11 = textureSample(global_2, global_3, vec2<f32>(0.5f, 0.5f));\n"
    "    global = _e11;\n"
    "    phi_49_ = 0u;\n"
    "    loop {\n"
    "        let _e13 = phi_49_;\n"
    "        if (_e13 < 4u) {\n"
    "            let _e17 = global_1.member[_e13];\n"
    "            let _e18 = global;\n"
    "            global = (_e18 + _e17);\n"
    "            continue;\n"
    "        } else {\n"
    "            break;\n"
    "        }\n"
    "        continuing {\n"
    "            phi_49_ = (_e13 + 4u);\n"
    "        }\n"
    "    }\n"
    "    return;\n"
    "}\n"
    "\n"
    "@fragment \n"
    "fn main() -> @location(0) vec4<f32> {\n"
    "    function_();\n"
    "    let _e1 = global;\n"
    "    return _e1;\n"
    "}\n";

/* A module that makes the translator panic (a switch on a floating-point value): the panic has to
 * be caught inside the library, which shows that unwinding works in the finished file. */
static const uint32_t panicking[] = {
    0x07230203, 0x00010000, 0x00000000, 0x00000016, 0x00000000, 0x00020011, 0x00000001, 0x0003000e,
    0x00000000, 0x00000001, 0x0006000f, 0x00000004, 0x00000008, 0x6e69616d, 0x00000000, 0x00000007,
    0x00030010, 0x00000008, 0x00000007, 0x00040047, 0x00000007, 0x0000001e, 0x00000000, 0x00020013,
    0x00000001, 0x00030021, 0x00000002, 0x00000001, 0x00030016, 0x00000003, 0x00000020, 0x00040017,
    0x00000004, 0x00000003, 0x00000004, 0x00040015, 0x00000005, 0x00000020, 0x00000000, 0x00040020,
    0x00000006, 0x00000003, 0x00000004, 0x0004003b, 0x00000006, 0x00000007, 0x00000003, 0x0004002b,
    0x00000003, 0x00000009, 0x3f800000, 0x0007002c, 0x00000004, 0x0000000a, 0x00000009, 0x00000009,
    0x00000009, 0x00000009, 0x00050036, 0x00000001, 0x00000008, 0x00000000, 0x00000002, 0x000200f8,
    0x00000014, 0x000300fb, 0x00000009, 0x00000015, 0x000200f8, 0x00000015, 0x000100fd, 0x00010038,
};

static int failures;

static void check(int passed, const char *what) {
    printf("%s: %s\n", passed ? "ok" : "FAILED", what);
    failures += !passed;
}

int main(int argc, char **argv) {
    if (argc != 2) {
        fprintf(stderr, "usage: smoke-test <full path of the library>\n");
        return 2;
    }
    library_handle library = open_library(argv[1]);
    if (!library) {
        print_load_error();
        return 1;
    }

#define FUNCTION(result_type, name, parameters)                                                    \
    result_type(*name) parameters = (result_type(*) parameters)find_symbol(library, #name);        \
    if (!name) {                                                                                   \
        fprintf(stderr, "the library does not export %s\n", #name);                               \
        return 1;                                                                                  \
    }
    FUNCTION(uint32_t, cbshader_abi_version, (void))
    FUNCTION(const char *, cbshader_naga_version, (void))
    FUNCTION(cbshader_result *, cbshader_translate,
             (const uint32_t *, size_t, const cbshader_options *))
    FUNCTION(uint32_t, cbshader_result_status, (const cbshader_result *))
    FUNCTION(const uint8_t *, cbshader_result_wgsl, (const cbshader_result *, size_t *))
    FUNCTION(const uint8_t *, cbshader_result_message, (const cbshader_result *, size_t *))
    FUNCTION(const uint8_t *, cbshader_result_warnings, (const cbshader_result *, size_t *))
    FUNCTION(void, cbshader_result_free, (cbshader_result *))

    const size_t word_count = sizeof shader / sizeof shader[0];
    size_t length = 0;

    printf("interface %u.%u, naga %s\n", (unsigned)(cbshader_abi_version() >> 16),
           (unsigned)(cbshader_abi_version() & 0xffff), cbshader_naga_version());
    check(cbshader_abi_version() == (((uint32_t)CBSHADER_ABI_MAJOR << 16) | CBSHADER_ABI_MINOR),
          "the interface version is the header's");

    cbshader_options options;
    memset(&options, 0, sizeof options);
    options.struct_size = sizeof options;
    cbshader_result *result = cbshader_translate(shader, word_count, &options);
    const char *wgsl = (const char *)cbshader_result_wgsl(result, &length);
    printf("%.*s\n", (int)length, wgsl);
    check(cbshader_result_status(result) == CBSHADER_STATUS_OK, "a shader is translated");
    check(length == sizeof expected_wgsl - 1 && memcmp(wgsl, expected_wgsl, length) == 0,
          "the WGSL is the expected text");
    cbshader_result_message(result, &length);
    check(length == 0, "a success has no message");
    cbshader_result_warnings(result, &length);
    check(length == 0, "this shader has no warnings");
    cbshader_result_free(result);

    result = cbshader_translate(shader, word_count - 1, NULL);
    check(cbshader_result_status(result) == CBSHADER_STATUS_INVALID_INPUT,
          "a truncated module is invalid input");
    cbshader_result_free(result);

    result = cbshader_translate(panicking, sizeof panicking / sizeof panicking[0], NULL);
    const char *message = (const char *)cbshader_result_message(result, &length);
    printf("message: %.*s\n", (int)length, message);
    check(cbshader_result_status(result) == CBSHADER_STATUS_INTERNAL_ERROR && length > 0,
          "a panic inside the translator comes back as an internal error");
    cbshader_result_free(result);
    cbshader_result_free(NULL);

    printf(failures ? "SMOKE TEST FAILED\n" : "SMOKE TEST PASSED\n");
    return failures != 0;
}
