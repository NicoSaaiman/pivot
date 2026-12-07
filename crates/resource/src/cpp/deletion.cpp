#include <filesystem>
#include <string>
#include <system_error>

#include "utils.h"

extern "C" {
	int delete_cgroup(const char* name) {
		if (name == nullptr) {
			return -1;
		}

		try {
			std::string cgroup_name(name);

			if (!isValidCgroupName(cgroup_name)) {
				return -1;
			}

			fs::path cgroup_path = CGROUP_ROOT / cgroup_name;

			std::error_code error;
			bool removed = fs::remove(cgroup_path, error);

			if (error || !removed) {
				return -1;
			}

			return 0;
		}
		catch (...) {
			return -1;
		}
	}
}
