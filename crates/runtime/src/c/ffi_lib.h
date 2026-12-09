#ifndef FFI_LIB_H
#define FFI_LIB_H

#include <stddef.h>
#include <sys/types.h>

#include "process_state.h"

typedef struct {
    const char *command;
    const char **args;
    size_t argc;
    const char **env_keys;
    const char **env_values;
    size_t env_count;
    const char *working_dir;
} CProcess;

pid_t ffi_create_process(const CProcess *process, int *start_fd);
int ffi_finish_process(pid_t pid, int start_fd, int start);
ProcessState ffi_get_process_state(pid_t pid);
int ffi_terminate_process(pid_t pid);
int ffi_wait_process_blocking(pid_t pid);

#endif
