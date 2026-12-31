#[derive(Clone, Debug)]
struct A(i32);
impl A {
    fn who(&self) -> &'static str {
        "own"
    }
    fn next(&self) -> i32 {
        3
    }
    fn cmp(&self, _: &A) -> i32 {
        9
    }
}
trait N {
    fn who(&self) -> &'static str {
        "N"
    }
}
impl N for A {}
trait M {
    fn who(self) -> &'static str
    where
        Self: Sized,
    {
        "M"
    }
}
impl M for A {}
trait T1 {
    fn a(&self) -> String
    where
        Self: Clone + N,
    {
        format!("{} {}", self.who(), self.clone().who())
    }
    fn b(&self) -> String
    where
        Self: Clone + M,
    {
        self.clone().who().to_string()
    }
    fn c(&self, o: &Self) -> String
    where
        Self: Ord,
    {
        format!("{:?}", self.cmp(o))
    }
    fn d<U: Clone>(&self, u: U) -> String
    where
        Self: Clone + N,
        U: N,
    {
        format!("{} {}", self.clone().who(), u.clone().who())
    }
}
impl T1 for A {}
impl T1 for u8 {}
trait T2<X> {
    fn e(&self, x: X) -> String
    where
        Self: Clone + N,
        X: N + Clone,
    {
        format!("{} {}", self.clone().who(), x.clone().who())
    }
}
impl T2<A> for A {}
struct S<T>(T);
impl<T> S<T> {
    fn f(&self) -> String
    where
        T: Clone + N,
    {
        format!("{} {}", self.0.who(), self.0.clone().who())
    }
}
fn main() {
    println!("{} {} {} {}", A(1).a(), A(1).b(), 5u8.c(&6), A(1).d(A(2)));
    println!("{} {}", A(1).e(A(2)), S(A(1)).f());
}
