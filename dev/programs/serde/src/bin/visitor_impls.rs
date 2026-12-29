//! Hand-written Serialize / Deserialize implementations with Visitors.
use serde::de::{self, IgnoredAny, MapAccess, SeqAccess, Unexpected, Visitor};
use serde::ser::{SerializeSeq, SerializeStruct};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
#[rustfmt::skip]
struct Rgb { r: u8, g: u8, b: u8 }

impl Serialize for Rgb {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut st = serializer.serialize_struct("Rgb", 3)?;
        st.serialize_field("r", &self.r)?;
        st.serialize_field("g", &self.g)?;
        st.serialize_field("b", &self.b)?;
        st.end()
    }
}

struct RgbVisitor;

impl<'de> Visitor<'de> for RgbVisitor {
    type Value = Rgb;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a colour as \"#rrggbb\", [r, g, b], a 24-bit integer or an object")
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<Rgb, E> {
        let bad = || E::invalid_value(Unexpected::Str(v), &self);
        let hex = v.strip_prefix('#').filter(|h| h.len() == 6).ok_or_else(bad)?;
        let n = u32::from_str_radix(hex, 16).map_err(|_| bad())?;
        RgbVisitor.visit_u64(n as u64)
    }

    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Rgb, E> {
        if v > 0xff_ffff {
            return Err(E::invalid_value(Unexpected::Unsigned(v), &self));
        }
        Ok(Rgb { r: (v >> 16) as u8, g: (v >> 8) as u8, b: v as u8 })
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Rgb, A::Error> {
        let r = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;
        let g = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(1, &self))?;
        let b = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(2, &self))?;
        Ok(Rgb { r, g, b })
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Rgb, A::Error> {
        let (mut r, mut g, mut b) = (None, None, None);
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "r" | "red" if r.is_some() => return Err(de::Error::duplicate_field("r")),
                "r" | "red" => r = Some(map.next_value()?),
                "g" | "green" => g = Some(map.next_value()?),
                "b" | "blue" => b = Some(map.next_value()?),
                _ => drop(map.next_value::<IgnoredAny>()?),
            }
        }
        Ok(Rgb {
            r: r.ok_or_else(|| de::Error::missing_field("r"))?,
            g: g.ok_or_else(|| de::Error::missing_field("g"))?,
            b: b.ok_or_else(|| de::Error::missing_field("b"))?,
        })
    }
}

impl<'de> Deserialize<'de> for Rgb {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(RgbVisitor)
    }
}

/// Serializes the running totals of a list instead of the list itself.
struct Cumulative<'a>(&'a [i32]);

impl Serialize for Cumulative<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(self.0.len()))?;
        let mut total = 0;
        for n in self.0 {
            total += n;
            seq.serialize_element(&total)?;
        }
        seq.end()
    }
}

fn main() {
    let inputs = [
        "\"#ff8000\"", "[1, 2, 3]", "255", r#"{"red":1,"green":2,"blue":3,"alpha":[0,{"x":1}]}"#,
        "\"ff8000\"", "\"#gg0000\"", "16777216", "-5", "[1, 2]", "[1, 2, 3, 4]", "[1, 999, 3]",
        r#"{"r":1,"g":2}"#, r#"{"r":1,"red":2}"#, "true", "null", "1.5",
    ];
    let mut failures = 0;
    for input in inputs {
        match serde_json::from_str::<Rgb>(input) {
            Ok(c) => println!("{input} -> {c:?} -> {}", serde_json::to_string(&c).unwrap()),
            Err(e) => {
                println!("{input} -> {e}");
                failures += 1;
            }
        }
    }
    println!("{}", serde_json::to_string(&Cumulative(&[1, 2, 3, 4, -10])).unwrap());
    println!("{failures} failures");
    std::process::exit(failures);
}
