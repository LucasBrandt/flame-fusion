use made::{count, keep, remove, twice, Describe, Fields};

trait Describe {
    fn describe(&self) -> Vec<String>;
}

/// Not a field's.
#[derive(Debug, Clone, Describe, PartialEq, Fields)]
struct Point {
    x: i32,
    #[label("the 'y' one")]
    pub y: Vec<Option<u8>>,
    #[cfg(any())]
    gone: i32,
    /// it's "documented"
    #[cfg(all())]
    z: &'static str,
}

#[twice(again)]
fn hello() {
    println!("hello");
}

#[remove]
fn hello(x: Nonsense) {}

macro_rules! passes {
    ($e:expr, $t:ty, $i:ident) => { made::trees!($e, $t, $i, $crate) };
}

struct Counter(u32);

impl Counter {
    #[twice]
    fn up(&mut self) {
        self.0 += 1;
    }

    #[keep]
    #[inline]
    fn get(&self) -> u32 {
        self.0
    }
}

mod inner {
    #[made::keep]
    pub mod deep {
        #[made::twice]
        pub fn f() {
            print!("deep ");
        }
    }
}

fn main() {
    println!("{}", made::trees!(a.b::<Vec<u8>>(x += -1, 1.0, 1E5, 'a, b'x') => &'a ..= "s\n" r#"r"# r#type { } []));
    println!("{}", made::text!(a.b::<Vec<u8>>(x += -1, 1., 1E5, 'a, b'x') =>   &'a ..= "s\n" r#"r"# { x } {y}));
    println!("{}", made::rebuilt!(a.b::<Vec<u8>>(x+= -1, 1.) => &'a { x } {y}));
    println!("{}", passes!(1 + 2, Vec<u8>, name));
    println!("{}", made::literals!());
    println!("{:?}", made::numbers! {});
    let v = 0;
    made::hygiene!(v);
    println!("{}", v);
    println!("{:?}", made::parsed!(some text));
    println!("{}", made::place!(abc "x y" (1,
        2)));
    let p = Point { x: 1, y: vec![Some(2), None], z: "z" };
    println!("{:#?}", p.describe());
    println!("{} {} {}", Point::FIELDS, Point::GONE, p == p.clone());
    hello();
    again();
    let mut c = Counter(0);
    c.up();
    println!("{}", c.get());
    inner::deep::f();
    println!();
    println!("{}, {}", count!(), count!());

    #[derive(Describe, Default)]
    struct Local {
        #[label("in a function")]
        a: u8,
    }
    #[twice]
    fn local() {
        println!("local {:?}", Local::default().describe());
    }
    local();
}
