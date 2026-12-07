#ifndef UTILS_H
#define UTILS_H

#include <filesystem>
#include <string>

namespace fs = std::filesystem;

extern fs::path CGROUP_ROOT;

bool isValidCgroupName(const std::string& name);
std::string readCgroupFile(const std::string& path);
void writeCgroupFile(const std::string& path, const std::string& value);

#endif
