//! EnumMessage, EnumProperty, IntoStaticStr and AsRefStr in an error-code catalogue.
use strum::{AsRefStr, Display, EnumIter, EnumMessage, EnumProperty, IntoEnumIterator, IntoStaticStr};

/// Documented on the type, which is not part of any variant.
#[derive(Debug, Clone, Copy, PartialEq, EnumIter, EnumMessage, EnumProperty, AsRefStr, Display)]
#[strum(serialize_all = "kebab-case")]
enum Problem {
    /// The file could not be found.
    ///
    /// Check the spelling of the path,
    /// and the current directory.
    #[strum(message = "file not found", detailed_message = "the path does not name an existing file")]
    #[strum(props(code = "E001", severity = "error", exit = 3, fatal = true))]
    NotFound,
    /// Something is deprecated.
    #[strum(message = "deprecated option", props(code = "W010", severity = "warning", fatal = false))]
    Deprecated,
    #[strum(detailed_message = "only a detail", serialize = "odd", serialize = "strange-thing")]
    #[strum(props(code = "X999", weight = -5))]
    StrangeThing,
    Bare,
    #[strum(disabled, message = "never shown", props(code = "S000"))]
    Secret,
}

#[derive(Debug, IntoStaticStr, AsRefStr)]
#[strum(prefix = "color/")]
#[allow(dead_code)]
enum Paint<'a, T: Default> {
    #[strum(serialize = "r", serialize = "red")]
    Red,
    Custom { name: &'a str },
    Mixed(T, T),
}

#[derive(Debug, IntoStaticStr)]
#[strum(const_into_str, serialize_all = "UPPERCASE")]
enum Method {
    Get,
    Post,
    #[strum(to_string = "PROPFIND")]
    WebDav,
}

const DEFAULT_METHOD: &str = Method::Post.into_str();

fn report(p: Problem) -> String {
    let code = p.get_str("code").unwrap_or("----");
    let text = p.get_message().or_else(|| p.get_documentation()).unwrap_or("(no message)");
    format!("{code} [{}] {p}: {text}", p.get_str("severity").unwrap_or("note"))
}

fn describe<M: EnumMessage + ?Sized>(m: &M) -> [Option<&'static str>; 3] {
    [m.get_message(), m.get_detailed_message(), m.get_documentation()]
}

fn main() {
    for p in Problem::iter() {
        println!("{}", report(p));
        println!("    {:?}", describe(&p));
        println!("    names={:?} as_ref={}", p.get_serializations(), p.as_ref());
        println!("    exit={:?} weight={:?} fatal={:?} code as int={:?}",
            p.get_int("exit"), p.get_int("weight"), p.get_bool("fatal"), p.get_int("code"));
    }
    println!("{:?} {:?}", describe(&Problem::Secret), Problem::Secret.get_str("code"));

    let paints: [Paint<u8>; 3] = [Paint::Red, Paint::Custom { name: "teal" }, Paint::Mixed(1, 2)];
    for paint in &paints {
        let name: &'static str = paint.into();
        println!("{name} {} {paint:?}", paint.as_ref().len());
    }
    let owned: &'static str = Paint::Mixed("a", "b").into();
    println!("{owned}");

    println!("{DEFAULT_METHOD} {}", [Method::Get, Method::WebDav].map(|m| m.into_str()).join("+"));

    let worst = [Problem::Deprecated, Problem::Bare, Problem::NotFound]
        .into_iter()
        .filter(|p| p.get_bool("fatal").unwrap_or_default())
        .max_by_key(|p| p.get_int("exit"));
    if let Some(problem) = worst {
        eprintln!("fatal: {}", report(problem));
        std::process::exit(problem.get_int("exit").map_or(1, |n| n as i32));
    }
}
