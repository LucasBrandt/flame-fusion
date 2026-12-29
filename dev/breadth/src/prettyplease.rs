//# prettyplease = "0.3"
//# syn = { version = "3", features = ["full"] }
fn main() {
    let input = "use a::{b,c}; struct S<T:Clone>{x:Vec<T>,y:u8} fn f(a:i32)->i32{ let v=vec![1,2]; if a>1{ match a { 1|2=>3, _ if a<0 => {return 1;} n=>n+1 } } else { v.iter().map(|x|x+1).filter(|x| *x > 1000000).collect::<Vec<_>>().len() as i32 + some_function(first_argument, second) } }";
    let file = syn::parse_file(input).unwrap();
    print!("{}", prettyplease::unparse(&file));
}
