#ifndef PROCESS_H
#define PROCESS_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

int attach_process(const char* name, int32_t pid);
int attach_current_process(const char* name);

#ifdef __cplusplus
}
#endif

#endif
