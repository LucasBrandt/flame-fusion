//! Builders and static dispatch, both derived.
use derive_builder::Builder;
use enum_dispatch::enum_dispatch;

#[derive(Debug, Clone, Builder, PartialEq)]
#[builder(setter(into), build_fn(validate = "Self::validate"))]
struct Canvas {
    title: String,
    #[builder(default = "80")]
    width: u32,
    #[builder(default)]
    shapes: Vec<String>,
    #[builder(setter(strip_option), default)]
    author: Option<String>,
}
impl CanvasBuilder {
    fn validate(&self) -> Result<(), String> {
        match self.width {
            Some(w) if w > 1000 => Err(format!("{w} is too wide")),
            _ => Ok(()),
        }
    }
}

#[enum_dispatch]
trait Shape {
    fn area(&self) -> f64;
    fn scale(&mut self, by: f64);
    fn name(&self) -> String {
        "shape".into()
    }
}
#[derive(Debug, Clone)]
struct Circle(f64);
#[derive(Debug, Clone)]
struct Rect {
    w: f64,
    h: f64,
}
impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
    fn scale(&mut self, by: f64) {
        self.0 *= by;
    }
}
impl Shape for Rect {
    fn area(&self) -> f64 {
        self.w * self.h
    }
    fn scale(&mut self, by: f64) {
        self.w *= by;
        self.h *= by;
    }
    fn name(&self) -> String {
        format!("{}x{}", self.w, self.h)
    }
}
#[enum_dispatch(Shape)]
#[derive(Debug, Clone)]
enum AnyShape {
    Circle,
    Rect,
}

fn main() {
    let c = CanvasBuilder::default().title("map").shapes(vec!["a".to_string()]).author("ann").build().unwrap();
    println!("{c:?}");
    println!("{}", CanvasBuilder::default().width(5u32).build().unwrap_err());
    println!("{}", CanvasBuilder::default().title("x").width(5000u32).build().unwrap_err());
    let mut b = CanvasBuilder::default();
    b.title("two").width(7u8);
    println!("{}", b.build().unwrap() == b.clone().build().unwrap());
    let mut shapes: Vec<AnyShape> = vec![Circle(1.0).into(), Rect { w: 2.0, h: 3.0 }.into()];
    for s in &mut shapes {
        s.scale(2.0);
        println!("{} {:.3} {s:?}", s.name(), s.area());
    }
    let r: Result<Rect, _> = shapes[1].clone().try_into();
    let e: Result<Circle, _> = shapes[1].clone().try_into();
    println!("{:?} {}", r, e.unwrap_err());
}
