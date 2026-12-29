#[derive(Debug, Clone, Copy, PartialEq)]
struct Mo(i32);
impl std::iter::Sum for Mo {
    fn sum<I: Iterator<Item = Mo>>(i: I) -> Mo {
        Mo(i.map(|m| m.0).sum())
    }
}
impl<'a> std::iter::Sum<&'a Mo> for Mo {
    fn sum<I: Iterator<Item = &'a Mo>>(i: I) -> Mo {
        Mo(i.map(|m| m.0 * 100).sum())
    }
}
fn main() {
    println!("{:?} {:?}", [Some(Mo(1)), Some(Mo(2))].into_iter().sum::<Option<Mo>>(), [Some(Mo(1)), None].into_iter().sum::<Option<Mo>>());
    println!("{:?}", [Mo(1), Mo(2)].iter().sum::<Mo>());
    println!(
        "{:?}",
        ["1", "x", "3"]
            .iter()
            .map(|s| {
                println!("p{s}");
                s.parse::<i32>().map_err(|e| e.to_string())
            })
            .product::<Result<i32, String>>()
    );
    println!(
        "{:?} {:?}",
        [Some(0.5), Some(0.25)].into_iter().sum::<Option<f64>>(),
        [Ok::<f32, ()>(0.1), Ok(0.2)].into_iter().sum::<Result<f32, ()>>()
    );
    println!("{:?}", Vec::<Option<i32>>::new().into_iter().product::<Option<i32>>());
}
