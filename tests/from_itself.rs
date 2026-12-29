// Every type is From itself, called by name or behind a parameter.
#[derive(Debug, PartialEq)] struct MyErr(u8); impl From<u8> for MyErr { fn from(x: u8) -> Self { MyErr(x + 1) } } impl From<String> for MyErr { fn from(_: String) -> Self { MyErr(0) } }
#[derive(Debug)] struct Other(String); impl From<MyErr> for Other { fn from(x: MyErr) -> Self { Other(format!("{:?}", x)) } }
fn go<E: From<MyErr>>(x: u8) -> Result<(), E> { Err(E::from(MyErr(x))) }
fn conv<T, U: From<T>>(x: T) -> U { U::from(x) } fn conv2<T, U>(x: T) -> U where T: Into<U> { x.into() } fn conv3<T, U: From<T>>(x: T) -> U { <U as From<T>>::from(x) }
#[derive(Debug)] struct Plain(u8);
fn main() {
    println!("{:?} {:?}", go::<MyErr>(1), go::<Other>(2)); println!("{:?} {:?}", conv::<_, MyErr>(MyErr(3)), conv::<_, MyErr>(3u8)); println!("{:?} {:?}", conv2::<_, MyErr>(MyErr(3)), conv3::<_, MyErr>(MyErr(3)));
    println!("{:?} {:?}", MyErr::from(MyErr(9)), <MyErr as From<MyErr>>::from(MyErr(8))); println!("{:?} {:?}", Plain::from(Plain(1)), conv::<_, Plain>(Plain(2)));
    println!("{:?} {}", conv::<_, String>(String::from("a")), conv::<_, u8>(4u8));
}
