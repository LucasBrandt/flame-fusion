use std::collections::HashMap;

macro_rules! hashmap {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut m = HashMap::new();
        $(m.insert($k, $v);)*
        m
    }};
}

macro_rules! max {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        let a = $x;
        let b = max!($($rest),+);
        if a > b { a } else { b }
    }};
}

macro_rules! point {
    ($name:ident { $($field:ident : $ty:ty = $def:expr),* }) => {
        #[derive(Debug, Clone, PartialEq)]
        struct $name { $($field: $ty),* }
        impl $name {
            fn new() -> Self { $name { $($field: $def),* } }
            fn fields() -> Vec<&'static str> { vec![$(stringify!($field)),*] }
        }
    };
}

point!(Config {
    port: u16 = 8080,
    host: String = "localhost".to_string(),
    debug: bool = false
});

macro_rules! swap {
    ($a:ident, $b:ident) => {
        let tmp = $a;
        $a = $b;
        $b = tmp;
    };
}

macro_rules! double_plus {
    ($e:expr) => {
        $e * 2 + 1
    };
}

macro_rules! calc {
    (eval $e:expr) => { println!("{} = {}", stringify!($e), $e) };
    (eval $e:expr, $(eval $es:expr),+) => {{ calc!(eval $e); calc!($(eval $es),+); }};
}

macro_rules! count {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + count!($($tail)*) };
}

macro_rules! impl_area {
    ($($t:ident => |$s:ident| $body:expr;)*) => {
        $(impl Area for $t { fn area(&self) -> f64 { let $s = self; $body } })*
    };
}

trait Area {
    fn area(&self) -> f64;
}
struct Sq(f64);
struct Circ(f64);
impl_area! {
    Sq => |s| s.0 * s.0;
    Circ => |c| 3.0 * c.0 * c.0;
}

macro_rules! state {
    ($($name:ident),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq)]
        enum State { $($name),+ }
        impl State {
            const ALL: &'static [State] = &[$(State::$name),+];
            fn name(self) -> &'static str { match self { $(State::$name => stringify!($name)),+ } }
        }
    };
}
state!(Idle, Running, Done,);

macro_rules! check {
    ($cond:expr, $($arg:tt)*) => { if !$cond { println!($($arg)*); } };
}

macro_rules! ops {
    ($($name:ident: $op:tt),*) => { $(fn $name(a: i32, b: i32) -> i32 { a $op b })* };
}
ops!(plus: +, minus: -, times: *);

fn main() {
    let m = hashmap! { "one" => 1, "two" => 2, };
    let mut keys: Vec<_> = m.iter().collect();
    keys.sort();
    println!("{:?}", keys);
    println!("{} {}", max!(3), max!(1, 9, 4 + 2));
    let c = Config::new();
    println!("{:?} {:?}", c, Config::fields());
    let (mut a, mut b) = (1, 2);
    let tmp = "untouched";
    swap!(a, b);
    println!("{} {} {}", a, b, tmp);
    println!("{}", double_plus!(3 + 4));
    calc!(eval 1 + 2, eval (3 * 4) - 5);
    println!("{}", count!(a b (c d) e));
    println!("{} {}", Sq(2.0).area(), Circ(2.0).area());
    println!("{:?} {}", State::ALL, State::Running.name());
    check!(a == 5, "a was {}, not {}", a, 5);
    println!("{} {} {}", plus(1, 2), minus(5, 3), times(4, 5));
    let v = 10;
    macro_rules! using_v {
        ($x:expr) => {
            $x + v
        };
    }
    println!("{}", using_v!(5));
}
