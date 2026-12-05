#include <cstdint>
#include <iostream>

extern "C" {
	void ffi_resource_configure(uint64_t memory_limit, uint64_t cpu_quota) {
		std::cout << "C++ resource configuration received:\n";
		std::cout << "Memory limit: " << memory_limit << " bytes\n";
		std::cout << "CPU quota: " << cpu_quota << "\n";
	}
}
