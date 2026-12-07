#include <cstdint>

#include "creation.h"
#include "deletion.h"
#include "process.h"
#include "resources.h"

extern "C" {
	int ffi_initialize_cgroups(const char* root_path) {
		return initialize_cgroups(root_path);
	}

	int ffi_create_cgroup(const char* name) {
		return create_cgroup(name);
	}

	int ffi_delete_cgroup(const char* name) {
		return delete_cgroup(name);
	}

	int ffi_set_memory_limit(const char* name, uint64_t memory_limit) {
		return set_memory_limit(name, memory_limit);
	}

	int ffi_set_cpu_quota(const char* name, uint64_t quota, uint64_t period) {
		return set_cpu_quota(name, quota, period);
	}

	int ffi_attach_process(const char* name, int32_t pid) {
		return attach_process(name, pid);
	}

	int ffi_attach_current_process(const char* name) {
		return attach_current_process(name);
	}
}
