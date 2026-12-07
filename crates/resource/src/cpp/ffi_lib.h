#ifndef FFI_LIB_H
#define FFI_LIB_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

int ffi_initialize_cgroups(const char* root_path);
int ffi_create_cgroup(const char* name);
int ffi_delete_cgroup(const char* name);
int ffi_set_memory_limit(const char* name, uint64_t memory_limit);
int ffi_set_cpu_quota(const char* name, uint64_t quota, uint64_t period);
int ffi_attach_process(const char* name, int32_t pid);
int ffi_attach_current_process(const char* name);

#ifdef __cplusplus
}
#endif

#endif
