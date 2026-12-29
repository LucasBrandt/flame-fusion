//! EnumString + Display: parsing commands, aliases, defaults and custom errors.
use std::str::FromStr;
use strum::{Display, EnumString, ParseError};

#[derive(Debug, PartialEq, EnumString, Display)]
#[strum(serialize_all = "kebab-case")]
enum Command {
    ListAll,
    #[strum(serialize = "rm", serialize = "remove", to_string = "delete")]
    Delete,
    #[strum(ascii_case_insensitive)]
    ShowHTTPStatus,
    #[strum(disabled)]
    Internal,
    Resize { width: u32, height: u32 },
    Goto(i64, Option<String>),
    #[strum(default)]
    Unknown(String),
}

macro_rules! cased {
    ($($name:ident = $style:literal),* $(,)?) => {
        $(
            #[derive(Debug, PartialEq, EnumString, Display)]
            #[strum(serialize_all = $style)]
            enum $name { DarkBlue, Red2Green, X }
        )*
        fn show_cases() {
            $(
                let all = [$name::DarkBlue, $name::Red2Green, $name::X];
                let texts = all.each_ref().map(|c| c.to_string());
                let ok = texts.iter().zip(&all).all(|(t, c)| t.parse::<$name>().as_ref() == Ok(c));
                println!("{:<22} {:<30} parses back: {ok}", $style, texts.join(" "));
            )*
        }
    };
}

cased! {
    Snake = "snake_case", Camel = "camelCase", Pascal = "PascalCase", Kebab = "kebab-case",
    Shouty = "SCREAMING_SNAKE_CASE", ShoutyKebab = "SCREAMING-KEBAB-CASE", Lower = "lowercase",
    Upper = "UPPERCASE", Title = "title_case", Mixed = "mixed_case", Train = "Train-Case",
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, EnumString, Display)]
#[strum(ascii_case_insensitive, prefix = "unit:", suffix = "!")]
enum Unit {
    #[strum(serialize = "m", serialize = "metre")]
    Metre,
    Second,
    #[strum(to_string = "kg")]
    Kilogram,
}

#[derive(Debug, PartialEq)]
struct BadPriority(String);

impl BadPriority {
    fn new(s: &str) -> Self {
        BadPriority(s.chars().rev().collect())
    }
}

#[derive(Debug, PartialEq, EnumString, Display)]
#[strum(parse_err_ty = BadPriority, parse_err_fn = BadPriority::new)]
enum Priority {
    #[strum(to_string = "low ({0})")]
    Low(u8),
    #[strum(to_string = "between {from} and {to:>4}")]
    Range { from: i32, to: i32 },
    High,
}

fn main() {
    for text in ["list-all", "rm", "remove", "delete", "Delete", "SHOW-http-STATUS", "internal", "resize", "goto", ""] {
        let cmd = Command::from_str(text).unwrap();
        println!("{text:<18} {cmd:<16} {cmd:?}");
    }
    println!("[{}] [{:>12}] [{:-^12}]", Command::Resize { width: 1, height: 2 }, Command::Delete, Command::ListAll);
    println!("{}", Command::Goto(5, None));
    show_cases();

    for unit in [Unit::Metre, Unit::Second, Unit::Kilogram] {
        println!("{unit} {unit:?}");
    }
    for text in ["M", "metre", "SECOND", "KG", "unit:kg!", "Metre ", "mile"] {
        match text.parse::<Unit>() {
            Ok(u) => println!("{text:?} is {u:?}"),
            Err(e @ ParseError::VariantNotFound) => println!("{text:?}: {e} ({e:?})"),
        }
    }
    println!("{:?}", Unit::try_from("second"));

    println!("{} / {} / {}", Priority::Low(3), Priority::Range { from: -1, to: 20 }, Priority::High);
    println!("{:?} {:?}", "High".parse::<Priority>(), "urgent".parse::<Priority>());

    let units: Result<Vec<Unit>, ParseError> = "m,second,kg".split(',').map(str::parse).collect();
    println!("{units:?}");
    let units: Vec<Unit> = "m,second,parsec".split(',').map(|u| u.parse().unwrap()).collect();
    println!("{units:?}");
}
