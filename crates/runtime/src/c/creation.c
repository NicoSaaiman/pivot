#include "creation.h"
#include "ffi_lib.h"


#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>

pid_t create_process(const CProcess *process, int *start_fd) {
	if (process == NULL || start_fd == NULL) {
		errno = EINVAL;
        	return -1;
    	}

    	int pipe_fd[2];

    	if (pipe(pipe_fd) == -1) {
        	return -1;
    	}

    	// Prevent the pipe descriptors from leaking across exec.
    	if (fcntl(pipe_fd[0], F_SETFD, FD_CLOEXEC) == -1 ||
        	fcntl(pipe_fd[1], F_SETFD, FD_CLOEXEC) == -1) {
        	int saved_errno = errno;
        	close(pipe_fd[0]);
        	close(pipe_fd[1]);
        	errno = saved_errno;
        	return -1;
    	}

    	pid_t child_pid = fork();

    	if (child_pid == -1) {
        	int saved_errno = errno;
        	close(pipe_fd[0]);
        	close(pipe_fd[1]);
        	errno = saved_errno;
        	return -1;
    	}

    	if (child_pid == 0) {
        	close(pipe_fd[1]);

        	char signal;
        	ssize_t bytes_read;

        	do {
            		bytes_read = read(pipe_fd[0], &signal, 1);
        	} while (bytes_read == -1 && errno == EINTR);

        	close(pipe_fd[0]);

        	// Only proceed when explicitly released by the parent.
        	if (bytes_read != 1 || signal != '1') {
            		_exit(EXIT_FAILURE);
        	}

        	char *arg_vec[process->argc + 2];

        	arg_vec[0] = (char *)process->command;

        	for (size_t i = 0; i < process->argc; i++) {
            		arg_vec[i + 1] = (char *)process->args[i];
        	}

        	arg_vec[process->argc + 1] = NULL;

        	execvp(process->command, arg_vec);

        	perror("execvp");
        	_exit(EXIT_FAILURE);
    	}

    	close(pipe_fd[0]);

	*start_fd = pipe_fd[1];

    	return child_pid;
}


static int send_child_signal(int fd, char signal) {
	ssize_t written;

    	do {
        	written = write(fd, &signal, 1);
    	} while (written == -1 && errno == EINTR);

    	int saved_errno = written == -1 ? errno : 0;

    	if (close(fd) == -1 && saved_errno == 0) {
        	saved_errno = errno;
    	}

    	if (saved_errno != 0) {
        	errno = saved_errno;
        	return -1;
    	}

    	if (written != 1) {
        	errno = EIO;
        	return -1;
    	}

    	return 0;
}

int finish_process(pid_t pid, int start_fd, int start) {
    	int result = send_child_signal(
        	start_fd,
        	start ? '1' : '0'
    	);

    	// If aborting, or if releasing failed, reap the child.
    	if (!start || result == -1) {
        	int status;
        	pid_t waited;

        	do {
            		waited = waitpid(pid, &status, 0);
        	} while (waited == -1 && errno == EINTR);

        	if (waited == -1 && result == 0) {
            		return -1;
        	}
    	}

    	return result;
}

// Returns number of successfully created processes
int create_processes(int num_to_create, pid_t *child_pids, char **argv) {
	int created_total = 0;

	for (int i = 0; i < num_to_create; i++) {
		child_pids[i] = fork();

		char *arg_vec[] = {
			"./basic",
			argv[i + 1],
			NULL
		};

		if (child_pids[i] == 0) {
			execvp(arg_vec[0], arg_vec);
			perror("execvp");
			_exit(EXIT_FAILURE);
		}

		if (child_pids[i] == -1) {
			perror("fork");
			child_pids[i] = 0;
			continue;
		}

		created_total++;
	}

	return created_total;
}
