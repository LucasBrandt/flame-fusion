// `?` on something whose type only the callers of a closure know.
#[derive(Debug)]
struct Mine(String);
impl From<std::num::ParseIntError> for Mine {
    fn from(e: std::num::ParseIntError) -> Mine {
        Mine(e.to_string())
    }
}

fn main() {
    let g = |x| -> Result<i32, String> { Ok(x? + 1) };
    println!("{:?} {:?}", g(Ok(1)), g(Err("e".to_string())));
    let h = |x| -> Option<i32> {
        let y: i32 = x?;
        Some(y * 2)
    };
    println!("{:?} {:?}", h(Some(4)), h(None));
    let conv = |x| -> Result<i32, Mine> {
        let y: i32 = x?;
        Ok(y)
    };
    println!("{:?} {:?}", conv("5".parse::<i32>()), conv("z".parse::<i32>()));
    let two = |a, b| -> Result<String, Box<dyn std::error::Error>> { Ok(format!("{}{}", a?, b?)) };
    println!("{:?}", two("1".parse::<i32>(), "2.5".parse::<f64>()).unwrap());
    println!("{}", two("x".parse::<i32>(), "2.5".parse::<f64>()).unwrap_err());
    println!("{}", two("1".parse::<i32>(), "y".parse::<f64>()).unwrap_err());
    let list = |v| {
        let v: Vec<i32> = v?;
        Some(v.len())
    };
    println!("{:?} {:?}", list(Some(vec![1, 2])), list(None));
    let all: Option<Vec<i32>> = vec![Some(1), None].into_iter().map(|x| Some(x? + 1)).collect();
    println!("{:?}", all);
}
