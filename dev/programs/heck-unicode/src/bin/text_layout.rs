//! Case conversion, graphemes, display width and wrapping.
use heck::{ToKebabCase, ToLowerCamelCase, ToPascalCase, ToShoutySnakeCase, ToSnakeCase, ToTitleCase};
use textwrap::{dedent, fill, indent, wrap, Options};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

fn boxed(lines: &[&str]) -> String {
    let w = lines.iter().map(|l| l.width()).max().unwrap_or(0);
    let mut out = format!("┌{}┐\n", "─".repeat(w + 2));
    for l in lines {
        out += &format!("│ {l}{} │\n", " ".repeat(w - l.width()));
    }
    out + &format!("└{}┘", "─".repeat(w + 2))
}

fn main() {
    for name in ["XMLHttpRequest", "some_field_name", "Hello world 2x", "ÉtéIndien"] {
        println!("{} {} {} {} {} | {}", name.to_snake_case(), name.to_kebab_case(), name.to_pascal_case(), name.to_lower_camel_case(), name.to_shouty_snake_case(), name.to_title_case());
    }
    let s = "e\u{301}a🇳🇴👩‍👧x";
    println!("{} chars, {:?}", s.chars().count(), s.graphemes(true).collect::<Vec<_>>());
    println!("{}", s.graphemes(true).rev().collect::<String>());
    println!("{:?}", "Don't panic (32.5 times)!".unicode_words().collect::<Vec<_>>());
    println!("{:?}", "One. Two? Three".unicode_sentences().collect::<Vec<_>>());
    println!("{:?}", "a b,c".split_word_bound_indices().collect::<Vec<_>>());
    println!("{} {} {:?}", "日本".width(), "abc".width(), 'é'.width());
    println!("{}", boxed(&["日本語", "text", "ünï"]));
    let text = "Memory safety without garbage collection, and concurrency without data races.";
    println!("{}", fill(text, 28));
    let opts = Options::new(24).initial_indent("* ").subsequent_indent("  ").break_words(false);
    for line in wrap(text, &opts) {
        println!("{line:?}");
    }
    println!("{}", indent(&dedent("    a\n      b\n    c"), "> "));
}
