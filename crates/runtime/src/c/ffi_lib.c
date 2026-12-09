#include <stddef.h>

#include "ffi_lib.h"
#include "creation.h"
#include "monitoring.h"
#include "deletion.h"

pid_t ffi_create_process(const CProcess *process, int *start_fd) {
	return create_process(process, start_fd);	
}

int ffi_finish_process(pid_t pid, int start_fd, int start) {
	return finish_process(pid, start_fd, start);
}

ProcessState ffi_get_process_state(pid_t pid) {
	return get_process_state(pid);
}

int ffi_terminate_process(pid_t pid) {
	return terminate_process(pid);
}

int ffi_wait_process_blocking(pid_t pid) {
	return wait_process_blocking(pid);
}
