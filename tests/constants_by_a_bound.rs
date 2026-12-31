trait Named { const NAME: &'static str; fn make() -> Self; fn show(&self) -> String; }
impl Named for u8 { const NAME: &'static str = "u8"; fn make() -> u8 { 5 } fn show(&self) -> String { format!("{}u8", self) } }
impl Named for bool { const NAME: &'static str = "bool"; fn make() -> bool { true } fn show(&self) -> String { format!("{}!", self) } }
trait Route { const OF: &'static str; const LEN: usize; fn go(&self) -> String; fn other() -> String; }
impl<F, T> Route for F where F: Fn() -> T, T: Named {
    const OF: &'static str = T::NAME;
    const LEN: usize = T::NAME.len() + 1;
    fn go(&self) -> String { self().show() + T::NAME }
    fn other() -> String { T::make().show() }
}
fn one() -> u8 { 1 }
fn no() -> bool { false }
fn run<R: Route>(r: R) -> String { format!("{} {} {} {}", R::OF, R::LEN, r.go(), R::other()) }
fn opaque() -> impl Route { one }
fn of<R: Route>(_: &R) -> &'static str { R::OF }
fn main() {
    println!("{} | {}", run(one), run(no));
    println!("{}", run(|| 3u8));
    println!("{}", of(&opaque()));
}
