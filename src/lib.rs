mod ffi {
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

use crate::ffi::{bpf_object, bpf_object__open};
use std::ffi::CString;

pub fn load_object(file_name: &str) -> Result<(), String> {
    let path = CString::new(file_name)
        .map_err(|e| format!("Here's why we can't create a new CString: {}", e))?;

    let obj_struct = unsafe { bpf_object__open(path.as_ptr() as *const u8) };

    if obj_struct.is_null() {
        return Err(String::from("File doesn't exist"));
    }

    let obj = unsafe { ffi::bpf_object__load(obj_struct) };

    if obj != 0 {
        Err(String::from("Failed to load object"))
    } else {
        Ok(())
    }
}
