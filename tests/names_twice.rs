// Methods for a `&String` and a `Box<String>` both live in Ruby's String, next to String's own and what `str` has.
trait W {
    fn w(&self) -> String;
}

impl W for String {
    fn w(&self) -> String {
        "String".into()
    }
}

impl W for str {
    fn w(&self) -> String {
        "str".into()
    }
}

impl W for i32 {
    fn w(&self) -> String {
        "i32".into()
    }
}

impl<T: W> W for Box<T> {
    fn w(&self) -> String {
        format!("Box {}", (**self).w())
    }
}

impl<T: W> W for &T {
    fn w(&self) -> String {
        format!("&{}", (**self).w())
    }
}

fn main() {
    let x = Box::new(String::from("st"));
    println!("{} {} {}", x.w(), W::w(&&x), W::w(&&*x));
    println!("{}", Box::new(5).w());
    let y = String::from("st");
    println!("{} {}", [&y].iter().map(|e| e.w()).collect::<String>(), y.as_str().w());
}
