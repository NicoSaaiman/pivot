#ifndef UTILS_H
#define UTILS_H

#include <filesystem>
#include <string>
#include <climits>

namespace fs = std::filesystem;

extern fs::path CGROUP_ROOT;
extern char CGROUP_ROOT_C[PATH_MAX];

bool isValidCgroupName(const std::string& name);
std::string readCgroupFile(const std::string& path);
void writeCgroupFile(const std::string& path, const std::string& value);

#endif
