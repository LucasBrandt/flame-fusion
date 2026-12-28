use graph_demo::shout;
use shapes::solid::{Cube, Volume};
use shapes::{describe, point, Dot};
use small::Point;

fn main() {
    let p = point!(3, 4);
    let q: Dot = shapes::point!(5);
    println!("{} {} {:?}", p, q, p);
    println!("{}, {}", describe(&q), shapes::sum());
    println!("{}", Cube(3).report());
    println!("{} {}", vieux::r#async(21), small::twice(4));
    println!("{:?} {}", Point, small::extra());
    println!("{}", shout("Hello"));
    println!("{} {} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"), option_env!("NOT_THERE").is_some());
    println!("{} {}", module_path!(), cfg!(all(debug_assertions, not(test))));
}
