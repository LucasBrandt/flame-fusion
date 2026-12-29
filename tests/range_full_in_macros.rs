macro_rules! q { ($e:expr) => { println!("{:?}", &$e) } }
macro_rules! r { ($($e:expr),*) => { $( println!("{:?}", $e); )* } }
fn main() { println!("{:?}", &(..)); q!(..); r!(1..); r!(1, ..3, 1.., ..); r!(.., 2); }
