// cfg_select! where methods, constants and types of an impl or a trait stand.
trait Shape {
    cfg_select! {
        feature = "round" => {
            fn name(&self) -> &'static str { "round" }
        }
        _ => {
            fn name(&self) -> &'static str { "square" }
            fn sides(&self) -> u32;
        }
    }
    const N: u32;
}

struct S;

impl Shape for S {
    cfg_select! {
        unix => {
            const N: u32 = 7;
            fn sides(&self) -> u32 { 4 }
        }
        _ => {}
    }
}

impl S {
    fn before(&self) -> u32 { 1 }
    cfg_select! {
        all(unix, not(feature = "x")) => { fn picked(&self) -> u32 { self.before() + 1 } }
        _ => { fn picked(&self) -> u32 { 0 } }
    }
    fn after(&self) -> u32 { self.picked() + 1 }
}

fn main() {
    println!("{} {} {} {}", S.name(), S.sides(), S::N, S.after());
}
