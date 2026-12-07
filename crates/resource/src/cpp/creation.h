#ifndef CREATION_H
#define CREATION_H

#include <string>

#ifdef __cplusplus
extern "C" {
#endif

int initialize_cgroups(const char* root_path);
int create_cgroup(const char* name);

#ifdef __cplusplus
}
#endif

#endif
