struct L(i32);
impl Drop for L {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}
fn main() {
    unsafe {
        let mut x = L(1);
        let p = &raw mut x;
        let y = move || {
            let L(ref n) = x;
            *n
        };
        x = L(2);
        (*p).0 = 6;
        println!("{} {}", y(), x.0);
        let mut x = L(1);
        let p = &raw mut x;
        std::mem::drop(x);
        x = L(2);
        (*p).0 = 6;
        println!("{}", x.0);
        let mut x = L(1);
        let p = &raw mut x;
        let _ = x;
        x = L(2);
        (*p).0 = 6;
        println!("{}", x.0);
        let mut x = L(1);
        let p = &raw mut x;
        x;
        x = L(2);
        (*p).0 = 6;
        println!("{}", x.0);
        let mut x = L(1);
        let p = &raw mut x;
        for i in 5..7 {
            let o = {
                let y = x;
                if i == 5 {
                    x = L(i);
                } else {
                    x = L(9);
                };
                y.0
            };
            (*p).0 += 1;
            println!("{:?} {}", o, x.0);
        }
    }
}
