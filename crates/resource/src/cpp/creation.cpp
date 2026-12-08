#include <cctype>
#include <climits>
#include <cstring>
#include <filesystem>
#include <sstream>
#include <string>
#include <sys/types.h>
#include <system_error>
#include <unistd.h>

#include "utils.h"

fs::path CGROUP_ROOT;
char CGROUP_ROOT_C[PATH_MAX] = {};

extern "C" {
	int initialize_cgroups(const char* root_path) {
		if (root_path == nullptr || *root_path == '\0') {
			return -1;
		}

		try {
			fs::path root(root_path);

			if (!root.is_absolute()) {
				return -1;
			}

			std::error_code error;

			if (!fs::is_directory(root, error) || error) {
				return -1;
			}

			fs::path controllers_file = root / "cgroup.controllers";

			if (!fs::exists(controllers_file, error) || error) {
				return -1;
			}

			std::string controllers = readCgroupFile(controllers_file.string());

			bool has_cpu = false;
			bool has_memory = false;

			std::istringstream stream(controllers);
			std::string controller;

			while (stream >> controller) {
				if (controller == "cpu") {
					has_cpu = true;
				}
				else if (controller == "memory") {
					has_memory = true;
				}
			}

			if (!has_cpu || !has_memory) {
				return -1;
			}

			fs::path manager_cgroup = root / "manager";

			if (!fs::create_directory(manager_cgroup, error) && error) {
				return -1;
			}

			pid_t pid = getpid();

			writeCgroupFile(
				(manager_cgroup / "cgroup.procs").string(),
				std::to_string(pid)
			);

			writeCgroupFile(
				(root / "cgroup.subtree_control").string(),
				"+cpu +memory"
			);

			std::string enabled_controllers = readCgroupFile(
				(root / "cgroup.subtree_control").string()
			);

			bool cpu_enabled = false;
			bool memory_enabled = false;

			std::istringstream enabled_stream(enabled_controllers);

			while (enabled_stream >> controller) {
				if (controller == "cpu") {
					cpu_enabled = true;
				}
				else if (controller == "memory") {
					memory_enabled = true;
				}
			}

			if (!cpu_enabled || !memory_enabled) {
				return -1;
			}

			CGROUP_ROOT = fs::canonical(root);

			std::string root_string = CGROUP_ROOT.string();

			if (root_string.size() >= sizeof(CGROUP_ROOT_C)) {
				return -1;
			}

			std::strcpy(CGROUP_ROOT_C, root_string.c_str());

			return 0;
		}
		catch (...) {
			return -1;
		}
	}

	int create_cgroup(const char* name) {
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
			bool created = fs::create_directory(cgroup_path, error);

			if (error || !created) {
				return -1;
			}

			return 0;
		}
		catch (...) {
			return -1;
		}
	}
}
