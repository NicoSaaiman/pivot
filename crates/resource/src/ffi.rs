use crate::errors::Result;

unsafe extern "C" {
    fn ffi_resource_configure(memory_limit: u64, cpu_quota: u64);
}

pub fn resource_configure(memory_limit: u64, cpu_quota: u64) -> Result<()> {
    unsafe {
        ffi_resource_configure(memory_limit, cpu_quota)
    };

    Ok(())
}
