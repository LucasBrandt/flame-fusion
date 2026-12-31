trait W {
    fn w(&self) -> String;
    fn m(&mut self) -> String {
        format!("m {}", self.w())
    }
    fn by(self) -> String
    where
        Self: Sized,
    {
        format!("by {}", self.w())
    }
}
impl W for u8 {
    fn w(&self) -> String {
        "u8".into()
    }
}
impl<T: W + ?Sized> W for &T {
    fn w(&self) -> String {
        format!("&{}", (**self).w())
    }
}
impl<T: W + ?Sized> W for &mut T {
    fn w(&self) -> String {
        format!("&mut {}", (**self).w())
    }
}
impl<T: W + ?Sized> W for Box<T> {
    fn w(&self) -> String {
        format!("Box {}", (**self).w())
    }
}
fn a<T: W>(t: &T) -> String {
    format!("{} | {} | {}", t.w(), t.by(), (*t).w())
}
fn b<T: W>(t: &mut T) -> String {
    format!("{} | {} | {}", t.w(), t.m(), t.by())
}
fn c<T: W>(t: Box<T>) -> String {
    format!("{} | {}", t.w(), t.by())
}
fn d<T: W>(t: &Box<T>) -> String {
    format!("{} | {}", t.w(), t.by())
}
fn e<T: W>(mut t: Box<T>) -> String {
    format!("{} | {}", (&mut t).by(), (&mut *t).by())
}
fn main() {
    println!("{}", a(&Box::new(1u8)));
    println!("{}", a(&Box::new(&1u8)));
    println!("{}", a(&&1u8));
    println!("{}", a(&&Box::new(1u8)));
    println!("{}", b(&mut Box::new(1u8)));
    println!("{}", b(&mut Box::new(&1u8)));
    println!("{}", b(&mut &mut 1u8));
    println!("{}", b(&mut 1u8));
    println!("{}", c(Box::new(Box::new(1u8))));
    println!("{}", c(Box::new(&1u8)));
    println!("{}", c(Box::new(1u8)));
    println!("{}", d(&Box::new(Box::new(1u8))));
    println!("{}", d(&Box::new(&1u8)));
    println!("{}", d(&Box::new(1u8)));
    println!("{}", e(Box::new(Box::new(1u8))));
    println!("{}", e(Box::new(&1u8)));
    println!("{}", e(Box::new(1u8)));
}
