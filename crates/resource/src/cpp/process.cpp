#include <cerrno>
#include <climits>
#include <cstdint>

#include <fcntl.h>
#include <unistd.h>

#include "utils.h"

static size_t intToString(pid_t value, char* buffer) {
	char temp[16];
	size_t length = 0;

	do {
		temp[length++] = '0' + (value % 10);
		value /= 10;
	} while (value > 0);

	for (size_t i = 0; i < length; i++) {
		buffer[i] = temp[length - i - 1];
	}

	return length;
}

extern "C" {
	int attach_process(const char* name, int32_t pid) {
		if (name == nullptr || CGROUP_ROOT_C[0] == '\0' || pid <= 0) {
			errno = EINVAL;
			return -1;
	    	}

	    	char path[PATH_MAX];

	    	size_t root_length = 0;
	    	while (CGROUP_ROOT_C[root_length] != '\0') {
			root_length++;
	    	}

	    	size_t name_length = 0;
	    	while (name[name_length] != '\0') {
			name_length++;
	    	}

	    	if (name_length == 0) {
			errno = EINVAL;
			return -1;
	    	}

	    	for (size_t i = 0; i < name_length; i++) {
			char c = name[i];

			if (!((c >= 'a' && c <= 'z') ||
		      		(c >= 'A' && c <= 'Z') ||
		      		(c >= '0' && c <= '9') ||
		      		c == '-' || c == '_')) {
		    		errno = EINVAL;
		    		return -1;
			}
	    	}

	    	const char suffix[] = "/cgroup.procs";
	    	const size_t suffix_length = sizeof(suffix);

	    	if (root_length + 1 + name_length + suffix_length > sizeof(path)) {
			errno = ENAMETOOLONG;
			return -1;
	    	}

	    	size_t offset = 0;

	    	for (size_t i = 0; i < root_length; i++) {
			path[offset++] = CGROUP_ROOT_C[i];
	    	}

	    	path[offset++] = '/';

	    	for (size_t i = 0; i < name_length; i++) {
			path[offset++] = name[i];
	    	}

	    	for (size_t i = 0; i < suffix_length; i++) {
			path[offset++] = suffix[i];
	    	}

	    	int fd = open(path, O_WRONLY | O_CLOEXEC);

	    	if (fd == -1) {
			return -1;
	    	}

	    	char pid_buffer[16];
	    	size_t pid_length = intToString(static_cast<pid_t>(pid), pid_buffer);

	    	ssize_t written;

	    	do {
			written = write(fd, pid_buffer, pid_length);
	    	} while (written == -1 && errno == EINTR);

	    	int saved_errno = written == -1 ? errno : 0;

	    	if (close(fd) == -1 && saved_errno == 0) {
			saved_errno = errno;
	    	}

	    	if (saved_errno != 0) {
			errno = saved_errno;
			return -1;
	    	}

	    	if (static_cast<size_t>(written) != pid_length) {
			errno = EIO;
			return -1;
	    	}

	    	return 0;
	}

	int attach_current_process(const char* name) {
		if (name == nullptr || CGROUP_ROOT_C[0] == '\0') {
			errno = EINVAL;
			return -1;
	    	}

		char path[PATH_MAX];

		size_t root_length = 0;
		while (CGROUP_ROOT_C[root_length] != '\0') {
			root_length++;
		}

		size_t name_length = 0;
		while (name[name_length] != '\0') {
			name_length++;
		}

		if (name_length == 0) {
			errno = EINVAL;
			return -1;
		}

		for (size_t i = 0; i < name_length; i++) {
			char c = name[i];

			if (!((c >= 'a' && c <= 'z') ||
				(c >= 'A' && c <= 'Z') ||
				(c >= '0' && c <= '9') ||
				c == '-' || c == '_')) {
				errno = EINVAL;
				return -1;
			}
		}

		const char suffix[] = "/cgroup.procs";
		const size_t suffix_length = sizeof(suffix);

		if (root_length + 1 + name_length + suffix_length > sizeof(path)) {
			errno = ENAMETOOLONG;
			return -1;
		}

		size_t offset = 0;

		for (size_t i = 0; i < root_length; i++) {
			path[offset++] = CGROUP_ROOT_C[i];
		}

		path[offset++] = '/';

		for (size_t i = 0; i < name_length; i++) {
			path[offset++] = name[i];
		}

		for (size_t i = 0; i < suffix_length; i++) {
			path[offset++] = suffix[i];
		}

		int fd = open(path, O_WRONLY | O_CLOEXEC);

		if (fd == -1) {
			return -1;
		}

		char pid[16];
		size_t pid_length = intToString(getpid(), pid);

		ssize_t written;

		do {
			written = write(fd, pid, pid_length);
		} while (written == -1 && errno == EINTR);

		int saved_errno = written == -1 ? errno : 0;

		if (close(fd) == -1 && saved_errno == 0) {
			saved_errno = errno;
		}

		if (saved_errno != 0) {
			errno = saved_errno;
			return -1;
		}

		if (static_cast<size_t>(written) != pid_length) {
			errno = EIO;
			return -1;
		}

		return 0;
	}
}
