// exit: 7
#![no_main]
#[no_mangle]
extern "C" fn main(argc: i32, argv: *const *const std::ffi::c_char) -> i32 {
    unsafe {
        println!("{} {}", argc, argv.is_null());
        for i in 1..argc as usize { println!("{:?}", std::ffi::CStr::from_ptr(*argv.add(i))); }
        println!("{}", (*argv.add(argc as usize)).is_null());
    }
    7
}
