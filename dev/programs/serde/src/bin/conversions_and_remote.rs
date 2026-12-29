//! try_from / into containers, remote derive, generic wrappers and validation.
use serde::{Deserialize, Serialize};
use serde_json::{from_value, json, to_value};
use std::marker::PhantomData;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
struct Email {
    local: String,
    domain: String,
}

impl TryFrom<String> for Email {
    type Error = String;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.split_once('@') {
            Some((l, d)) if d.contains('.') => Ok(Email { local: l.into(), domain: d.to_lowercase() }),
            _ => Err(format!("`{s}` is not an email address")),
        }
    }
}

impl From<Email> for String {
    fn from(e: Email) -> String {
        format!("{}@{}", e.local, e.domain)
    }
}

// Somebody else's crate, without serde support.
mod geometry {
    #[derive(Debug, Clone, PartialEq)]
    pub struct Point { pub x: f64, pub y: f64 }
    #[derive(Debug, Clone, PartialEq)]
    pub enum Shape {
        Circle { center: Point, radius: f64 },
        Empty,
    }
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "geometry::Point")]
struct PointDef {
    x: f64,
    #[serde(default)]
    y: f64,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "geometry::Shape", tag = "shape", rename_all = "lowercase")]
enum ShapeDef {
    Circle {
        #[serde(with = "PointDef")]
        center: geometry::Point,
        radius: f64,
    },
    Empty,
}

fn origin() -> geometry::Point {
    geometry::Point { x: 0.0, y: 0.0 }
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Drawing {
    #[serde(with = "ShapeDef")]
    main: geometry::Shape,
    #[serde(with = "PointDef", default = "origin")]
    anchor: geometry::Point,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default, bound(serialize = "T: Serialize", deserialize = "T: Deserialize<'de>"))]
struct Page<T, Marker = ()> {
    items: Vec<T>,
    next: Option<String>,
    #[serde(skip)]
    marker: PhantomData<Marker>,
}

impl<T, Marker> Default for Page<T, Marker> {
    fn default() -> Self {
        Page { items: Vec::new(), next: None, marker: PhantomData }
    }
}

fn main() -> Result<(), serde_json::Error> {
    let mail: Email = from_value(json!("Joe@Example.COM"))?;
    println!("{mail:?} -> {}", to_value(&mail)?);
    for bad in [json!("nobody"), json!("x@y"), json!(12)] {
        println!("{}", from_value::<Email>(bad).unwrap_err());
    }
    let page: Page<Email> = from_value(json!({"items": ["a@b.c", "d@e.f"]}))?;
    println!("{page:?}\n{}", serde_json::to_string(&page)?);
    println!("{:?}", from_value::<Page<u8, String>>(json!({}))?);

    let drawing: Drawing = from_value(json!({
        "main": {"shape": "circle", "center": {"x": 1.0}, "radius": 2}, "anchor": {"x": 3, "y": 4}
    }))?;
    println!("{drawing:#?}");
    let value = to_value(&drawing)?;
    println!("{value}");
    println!("{}", from_value::<Drawing>(value)? == drawing);
    println!("{:?}", from_value::<Drawing>(json!({"main": {"shape": "empty"}}))?);
    println!("{}", from_value::<Drawing>(json!({"main": {"shape": "square"}})).unwrap_err());

    let last: Page<Email> = serde_json::from_str("{\"items\": [\"ok@host.org\",\n \"broken\"]}")?;
    println!("not reached {last:?}");
    Ok(())
}
