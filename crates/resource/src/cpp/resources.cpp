#include <cstdint>
#include <string>

#include "utils.h"

extern "C" {
	int set_memory_limit(const char* name, uint64_t memory_limit) {
		if (name == nullptr) {
			return -1;
		}

		try {
			std::string cgroup_name(name);

			if (!isValidCgroupName(cgroup_name)) {
				return -1;
			}

			fs::path cgroup_path = CGROUP_ROOT / cgroup_name;
			fs::path memory_max_path = cgroup_path / "memory.max";

			writeCgroupFile(
				memory_max_path.string(),
				std::to_string(memory_limit)
			);

			return 0;
		}
		catch (...) {
			return -1;
		}
	}

	int set_cpu_quota(const char* name, uint64_t quota, uint64_t period) {
		if (name == nullptr || period == 0) {
			return -1;
		}

		try {
			std::string cgroup_name(name);

			if (!isValidCgroupName(cgroup_name)) {
				return -1;
			}

			fs::path cgroup_path = CGROUP_ROOT / cgroup_name;
			fs::path cpu_max_path = cgroup_path / "cpu.max";

			writeCgroupFile (
				cpu_max_path.string(),
				std::to_string(quota) + " " + std::to_string(period)
			);

			return 0;
		}
		catch (...) {
			return -1;
		}
	}
}
