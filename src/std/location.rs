use std::ffi::{CStr, CString};
use std::panic::Location;

impl<'a> Location<'a> {
    pub const fn file_as_c_str(&self) -> &'a CStr { Box::leak(Box::new(CString::new(self.file()).unwrap())).as_c_str() }
}
