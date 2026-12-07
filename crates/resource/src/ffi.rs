use std::ffi::{CString, c_char, c_int};

use crate::errors::Result;

unsafe extern "C" {
    fn ffi_initialize_cgroups(root_path: *const c_char) -> c_int;
    fn ffi_create_cgroup(name: *const c_char) -> c_int;
    fn ffi_delete_cgroup(name: *const c_char) -> c_int;
    fn ffi_set_memory_limit(name: *const c_char, memory_limit: u64) -> c_int;
    fn ffi_set_cpu_quota(name: *const c_char, quota: u64, period: u64) -> c_int;
    fn ffi_attach_process(name: *const c_char, pid: c_int) -> c_int;
    pub fn ffi_attach_current_process(name: *const c_char) -> c_int;
}

pub fn initialize_cgroups(root_path: &str) -> Result<c_int> {
    let root_path = CString::new(root_path)?;

    let result = unsafe { ffi_initialize_cgroups(root_path.as_ptr()) };

    Ok(result)
}

pub fn create_cgroup(name: &str) -> Result<c_int> {
    let name = CString::new(name)?;

    let result = unsafe { ffi_create_cgroup(name.as_ptr()) };

    Ok(result)
}

pub fn delete_cgroup(name: &str) -> Result<c_int> {
    let name = CString::new(name)?;

    let result = unsafe { ffi_delete_cgroup(name.as_ptr()) };

    Ok(result)
}

pub fn set_memory_limit(name: &str, memory_limit: u64) -> Result<c_int> {
    let name = CString::new(name)?;

    let result = unsafe { ffi_set_memory_limit(name.as_ptr(), memory_limit) };

    Ok(result)
}

pub fn set_cpu_quota(name: &str, quota: u64, period: u64) -> Result<c_int> {
    let name = CString::new(name)?;

    let result = unsafe { ffi_set_cpu_quota(name.as_ptr(), quota, period) };

    Ok(result)
}

pub fn attach_process(name: &str, pid: c_int) -> Result<c_int> {
    let name = CString::new(name)?;

    let result = unsafe { ffi_attach_process(name.as_ptr(), pid) };

    Ok(result)
}

pub fn attach_current_process(name: &str) -> Result<c_int> {
    let name = CString::new(name)?;

    let result = unsafe { ffi_attach_current_process(name.as_ptr()) };

    Ok(result)
}
