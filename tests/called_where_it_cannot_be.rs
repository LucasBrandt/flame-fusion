// Functions with a `where` that does not hold for the types it names: nobody can call them.
trait Foo { fn foo(&self) -> i32; }
#[allow(dead_code)]
fn foo<'a>(s: &'a mut ()) -> i32 where &'a mut (): Foo { s.foo() }
#[allow(dead_code)]
fn bar(s: String) -> i32 where for<'a> &'a String: Foo { (&s).foo() }
fn main() { println!("ok"); }
trait Has { fn it() -> i32; } impl Has for Vec<u8> { fn it() -> i32 { 3 } }
fn good() -> i32 where Vec<u8>: Has { <Vec<u8>>::it() }
#[allow(dead_code)] fn idle() -> i32 where Vec<u8>: Has, String: Clone { good() }
