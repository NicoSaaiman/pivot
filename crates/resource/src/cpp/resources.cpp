#include <cstdint>
#include <iostream>

extern "C" {
	int set_memory_limit(const char* name, uint64_t memory_limit) {
		std::cout << "Set memory limit: " << name << " limit: " << memory_limit << "\n";
		return 0;
	}

	int set_cpu_quota(const char* name, uint64_t quota, uint64_t period) {
		std::cout << "Set CPU quota: " << name << " quota: " << quota << " period: " << period << "\n";
		return 0;
	}
}
