#ifndef RESOURCES_H
#define RESOURCES_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

int set_memory_limit(const char* name, uint64_t memory_limit);
int set_cpu_quota(const char* name, uint64_t quota, uint64_t period);

#ifdef __cplusplus
}
#endif

#endif
