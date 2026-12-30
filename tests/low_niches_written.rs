// Numbers written over an Option whose None is one of them.
use std::num::NonZeroU16;
fn main() {
    unsafe {
        let mut o = NonZeroU16::new(5);
        let p = &raw mut o as *mut u16;
        *p = 0;
        println!("{:?} {}", o, *p);
        *p = 7;
        println!("{:?}", o);
        let mut b = [Some(true), None];
        let p = b.as_mut_ptr() as *mut u8;
        println!("{:?}", *(p as *const [u8; 2]));
        *p = 2;
        *p.add(1) = 0;
        println!("{:?}", b);
        let mut c = Some('x');
        if let Some(x) = &mut c {
            let q: *mut char = x;
            *q = 'y';
            q.cast::<u32>().write(0x7a);
            println!("{}", *q);
        }
        println!("{:?}", c);
        let mut n = Some(Some(false));
        *(&raw mut n as *mut u8) = 1;
        println!("{:?}", n);
    }
}
