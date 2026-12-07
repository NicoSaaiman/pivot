use std::ffi::c_int;

use crate::{errors::Result, ffi};

pub struct ResourceManager;

impl ResourceManager {
    pub fn new() -> Self {
        Self
    }

    pub fn initialize_cgroup(root_path: &str) -> Result<c_int> {
        let result = ffi::initialize_cgroups(root_path)?;
        Ok(result)
    }

    pub fn create_cgroup(&self, name: &str) -> Result<c_int> {
        let result = ffi::create_cgroup(name)?;
        Ok(result)
    }

    pub fn delete_cgroup(&self, name: &str) -> Result<c_int> {
        let result = ffi::delete_cgroup(name)?;
        Ok(result)
    }

    pub fn set_memory_limit(&self, name: &str, memory_limit: u64) -> Result<c_int> {
        let result = ffi::set_memory_limit(name, memory_limit)?;
        Ok(result)
    }

    pub fn set_cpu_quota(&self, name: &str, quota: u64, period: u64) -> Result<c_int> {
        let result = ffi::set_cpu_quota(name, quota, period)?;
        Ok(result)
    }

    pub fn attach_process(&self, name: &str, pid: c_int) -> Result<c_int> {
        let result = ffi::attach_process(name, pid)?;
        Ok(result)
    }
}
