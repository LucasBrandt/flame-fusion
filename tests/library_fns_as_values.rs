use std::str::FromStr;
#[derive(Debug)] enum U { A, B }
#[derive(Debug)] struct Bad;
impl FromStr for U { type Err = Bad; fn from_str(s: &str) -> Result<U, Bad> { match s { "a" => Ok(U::A), "b" => Ok(U::B), _ => Err(Bad) } } }
fn all<T: FromStr>(s: &str) -> Result<Vec<T>, T::Err> { s.split(',').map(str::parse).collect() }
fn main() { more();
    let u: Result<Vec<U>, Bad> = "a,b".split(',').map(str::parse).collect();
    println!("{:?}", u);
    let u: Vec<U> = "a,b".split(',').map(str::parse).map(Result::unwrap).collect();
    println!("{:?}", u);
    let u: Vec<f64> = "1,2".split(',').map(str::parse).collect::<Result<_, _>>().unwrap();
    println!("{:?}", u);
    let u = "1,2".split(',').map(str::parse::<u8>).collect::<Result<Vec<_>, _>>();
    println!("{:?}", u);
    let u: Option<U> = Some("b").map(str::parse).and_then(Result::ok);
    println!("{:?} {:?} {:?}", u, all::<U>("a,c").is_err(), all::<i8>("4,5"));
    let u: Vec<U> = ["a"].iter().map(|s| s.parse()).collect::<Result<_, _>>().unwrap();
    println!("{:?}", u);
    let u: Vec<Result<U, _>> = ["a"].into_iter().map(FromStr::from_str).collect();
    println!("{:?}", u);
}
#[derive(Debug, Clone, PartialEq)] struct Even(i32);
impl TryFrom<i32> for Even { type Error = String; fn try_from(n: i32) -> Result<Even, String> { if n % 2 == 0 { Ok(Even(n)) } else { Err(format!("{n} is odd")) } } }
pub fn more() {
    let v: Result<Vec<Even>, _> = vec![2, 4].into_iter().map(Even::try_from).collect();
    println!("{:?}", v);
    let v: Vec<Result<Even, String>> = vec![2, 5].into_iter().map(TryInto::try_into).collect();
    println!("{:?}", v);
    let v: Vec<Result<u8, _>> = vec![2, 500].into_iter().map(u8::try_from).collect();
    println!("{:?}", v);
    let e: Even = TryInto::try_into(8).unwrap();
    let r: Result<u8, _> = TryInto::<u8>::try_into(300i32);
    println!("{:?} {:?}", e, r);
    println!("{:?}", vec![Some(Some(1)), None, Some(None)].into_iter().map(Option::flatten).collect::<Vec<_>>());
    println!("{:?}", vec![vec!["a", "b"], vec![]].iter().map(|v| v.concat()).collect::<Vec<_>>());
    println!("{:?}", vec![vec![vec![1], vec![2]], vec![]].iter().map(|v| <[_]>::concat(v)).collect::<Vec<_>>());
    println!("{} {}", <[_]>::join(&["x", "y"], "-"), Iterator::sum::<i32>([1, 2].iter()));
    println!("{:?}", vec![vec![1, 2], vec![3]].into_iter().map(Vec::into_iter).map(Iterator::sum).collect::<Vec<i32>>());
    println!("{:?}", vec![Some(&3), None].into_iter().map(Option::<&i32>::cloned).collect::<Vec<Option<i32>>>());
    println!("{:?}", vec![Some(Ok::<i32, String>(3)), None, Some(Err("e".to_string()))].into_iter().map(Option::transpose).collect::<Vec<_>>());
    let c: Vec<String> = Iterator::collect(["p", "q"].iter().map(ToString::to_string));
    println!("{:?} {:?}", c, Iterator::collect::<std::collections::BTreeSet<_>>(c.iter().map(String::len)));
    println!("{:?}", ["5", "x"].map(str::parse::<i32>).map(|r| r.map_err(|e| e.to_string())));
    let f = str::parse::<u8>; println!("{:?} {:?}", f("7"), f("300").is_err());
}
