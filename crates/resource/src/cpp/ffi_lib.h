#ifndef FFI_LIB_H
#define FFI_LIB_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

void ffi_resource_configure(uint64_t memory_limit, uint64_t cpu_quota);

#ifdef __cplusplus
}
#endif

#endif
