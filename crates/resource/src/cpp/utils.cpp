#include <algorithm>
#include <cerrno>
#include <cstring>
#include <fstream>
#include <iterator>
#include <stdexcept>
#include <string>

#include <fcntl.h>
#include <unistd.h>

bool isValidCgroupName(const std::string& name) {
	if (name.empty()) {
		return false;
	}

	return std::all_of(
		name.begin(),
		name.end(),
		[](unsigned char c) {
			return std::isalnum(c) || c == '-' || c == '_';
		}
	);
}

std::string readCgroupFile(const std::string& path) {
	std::ifstream file(path);

	if (!file.is_open()) {
		throw std::runtime_error(
			"Failed to open " + path
		);
	}

	return std::string(
		std::istreambuf_iterator<char>(file),
		std::istreambuf_iterator<char>()
	);
}

void writeCgroupFile(const std::string& path, const std::string& value) {
	int fd = open(path.c_str(), O_WRONLY | O_CLOEXEC);

	if (fd == -1) {
		throw std::runtime_error(
			"Failed to open " + path + ": " + std::strerror(errno)
		);
	}

	ssize_t written;

	do {
		written = write(fd, value.data(), value.size());
	} while (written == -1 && errno == EINTR);

	int write_error = written == -1 ? errno : 0;

	int close_result = close(fd);
	int close_error = close_result == -1 ? errno : 0;

	if (write_error != 0) {
		throw std::runtime_error(
			"Failed to write to " + path + ": " + std::strerror(write_error)
		);
	}

	if (static_cast<size_t>(written) != value.size()) {
		throw std::runtime_error(
			"Incomplete write to " + path
		);
	}

	if (close_error != 0) {
		throw std::runtime_error(
			"Failed to close " + path + ": " + std::strerror(close_error)
		);
	}
}
