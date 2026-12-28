#[allow(non_camel_case_types)]
struct LAZY { __private_field: () }
static LAZY: LAZY = LAZY { __private_field: () };
struct Two { a: (), b: u8 }
type size_t = usize; type ssize = i64; type wide = ssize;
extern "C" { fn strlen(s: *const std::ffi::c_char) -> size_t; fn labs(x: wide) -> wide; }
fn main() {
    let t = Two { a: (), b: 3 };
    println!("{:?} {} {:?}", LAZY.__private_field, t.b, t.a);
    println!("{} {}", unsafe { strlen(c"hello".as_ptr()) }, unsafe { labs(-4) });
}
