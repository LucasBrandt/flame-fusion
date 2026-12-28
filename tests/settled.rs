use std::fmt::Debug;
fn show<T: Debug, E: Debug + ToString>(r: Result<T, E>) { match r { Ok(v) => println!("ok {v:?}"), Err(e) => println!("err {e:?} / {}", e.to_string()) } }
fn main() { show::<i32, _>(Err("x")); show::<i32, _>(Err(3)); let e = "k"; match 5 { 5 => println!("{e:?} {}", e.to_string()), _ => {} } }
