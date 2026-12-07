#include <cstdint>
#include <iostream>

extern "C" {
	int attach_process(const char* name, int32_t pid) {
		std::cout << "Attach process: " << name << " PID: " << pid << "\n";
		return 0;
	}

	int attach_current_process(const char* name) {
		std::cout << "Attach process: " << name << "\n";
		return 0;
	}
}
