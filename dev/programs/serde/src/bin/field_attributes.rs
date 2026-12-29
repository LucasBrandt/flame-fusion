//! Tour of the field and container attributes used in a typical web API model.
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;

fn default_page_size() -> u32 {
    25
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UserProfile {
    user_id: u64,
    #[serde(rename = "login")]
    user_name: String,
    #[serde(alias = "mail", alias = "e-mail")]
    email_address: Option<String>,
    #[serde(default)]
    is_admin: bool,
    #[serde(default = "default_page_size")]
    page_size: u32,
    #[serde(default, skip_serializing_if = "is_zero")]
    failed_logins: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tags: Vec<String>,
    #[serde(skip)]
    cached_display: String,
    #[serde(with = "duration_text")]
    session_length: std::time::Duration,
    #[serde(serialize_with = "as_hex", deserialize_with = "from_hex")]
    avatar_color: u32,
    #[serde(flatten)]
    extra: BTreeMap<String, serde_json::Value>,
}

mod duration_text {
    use super::*;
    use std::time::Duration;

    pub fn serialize<S: Serializer>(d: &Duration, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(&format_args!("{}s", d.as_secs()))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Duration, D::Error> {
        let text = String::deserialize(d)?;
        let digits = text
            .strip_suffix('s')
            .ok_or_else(|| serde::de::Error::custom(format!("missing unit in {text:?}")))?;
        digits.parse().map(Duration::from_secs).map_err(serde::de::Error::custom)
    }
}

fn as_hex<S: Serializer>(value: &u32, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&format!("#{value:06x}"))
}

fn from_hex<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
    let text: &str = Deserialize::deserialize(d)?;
    u32::from_str_radix(text.trim_start_matches('#'), 16).map_err(serde::de::Error::custom)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
#[allow(dead_code)]
struct StrictSettings {
    max_retries: u8,
    base_url: String,
}

fn main() -> Result<(), serde_json::Error> {
    let input = r##"{
        "userId": 42, "login": "ferris", "mail": "ferris@example.org",
        "sessionLength": "3600s", "avatarColor": "#ff8800",
        "theme": "dark", "beta": {"search": true}
    }"##;
    let mut user: UserProfile = serde_json::from_str(input)?;
    println!("{user:#?}");
    println!("{}", serde_json::to_string(&user)?);

    user.tags.extend(["staff".to_string(), "crab".to_string()]);
    user.failed_logins = 3;
    user.email_address = None;
    user.cached_display = "never written".into();
    let text = serde_json::to_string_pretty(&user)?;
    println!("{text}");
    let back: UserProfile = serde_json::from_str(&text)?;
    println!("equal after round trip: {}", back == user);
    println!("cached: {:?}", back.cached_display);

    for bad in [
        r#"{"max-retries": 3, "base-url": "http://x", "timeout": 1}"#,
        r#"{"max-retries": 300, "base-url": "http://x"}"#,
        r#"{"max-retries": 3}"#,
        r#"{"max-retries": 3, "max-retries": 4, "base-url": "u"}"#,
        r#"{"max-retries": 3, "base-url": "u"}"#,
    ] {
        match serde_json::from_str::<StrictSettings>(bad) {
            Ok(s) => println!("ok   {s:?}"),
            Err(e) => println!("fail {e}"),
        }
    }
    for (len, color) in [("10m", "#00ff00"), ("xs", "#00ff00"), ("10s", "#zz")] {
        let doc = format!(r#"{{"userId":1,"login":"a","sessionLength":"{len}","avatarColor":"{color}"}}"#);
        println!("{}", serde_json::from_str::<UserProfile>(&doc).unwrap_err());
    }
    Ok(())
}
