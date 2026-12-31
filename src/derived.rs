// Derives as source, for a struct that an attribute macro below them has made into something else: they go by
// what it was. (All others are a matter of `Cx::derives`, and of what Ruby's own Data can do.)
use crate::lexer::{lex, Tok, T};
use crate::modules::{group_end, item_at, visibility};

fn is(toks: &[Tok], i: usize, text: &str) -> bool {
    toks.get(i).is_some_and(|t| t.kind != T::Str && t.kind != T::Char && t.text == text)
}

// What stands between the commas.
fn parts(toks: &[Tok]) -> Vec<Vec<Tok>> {
    let mut out = vec![Vec::new()];
    let (mut depth, mut i) = (0, 0);
    let all = toks.to_vec();
    while i < all.len() {
        let end = if ["(", "[", "{"].iter().any(|b| is(&all, i, b)) { group_end(&all, i) } else { i + 1 };
        depth += is(&all, i, "<") as i32 - is(&all, i, ">") as i32 - 2 * (is(&all, i, ">>") as i32);
        if depth == 0 && is(&all, i, ",") {
            out.push(Vec::new());
        } else {
            let last = out.len() - 1;
            out[last].extend(all[i..end].iter().cloned());
        }
        i = end;
    }
    out.retain(|p| !p.is_empty());
    out
}

struct Shape {
    name: Tok,
    params: Vec<Vec<Tok>>, // without their defaults
    promises: Vec<Tok>, // what follows `where`
    fields: Vec<Tok>, // names or numbers
    round: bool,
}

// None for what this does not do.
fn shape(toks: &Vec<Tok>) -> Option<Shape> {
    let mut start = 0;
    while is(toks, start, "#") {
        let end = group_end(toks, start + 1);
        if toks[start..end].iter().any(|t| t.text == "packed") {
            return None;
        }
        start = end;
    }
    let at = visibility(toks, start).1;
    let it = item_at(toks, at).filter(|it| it.kind == "struct")?;
    let mut i = it.name + 1;
    let mut params = Vec::new();
    if is(toks, i, "<") {
        let from = i + 1;
        let mut depth = 1;
        while depth > 0 {
            i += 1;
            depth += is(toks, i, "<") as i32 - is(toks, i, ">") as i32 - 2 * (is(toks, i, ">>") as i32);
        }
        params = parts(&toks[from..i]);
        i += 1;
    }
    for p in params.iter_mut() {
        if let Some(k) = (0..p.len()).find(|k| is(p, *k, "=")) {
            p.truncate(k);
        }
    }
    let round = is(toks, i, "(");
    let mut inside = if round { group_end(toks, i) } else { i };
    let mut promises = Vec::new();
    if is(toks, inside, "where") {
        let from = inside + 1;
        while !is(toks, inside, "{") && !is(toks, inside, ";") {
            inside += 1;
        }
        promises = toks[from..inside].to_vec();
    }
    let body = if round { i } else { inside };
    let list = if is(toks, body, ";") { Vec::new() } else { parts(&toks[body + 1..group_end(toks, body) - 1]) };
    let types: Vec<&Tok> = params.iter().filter(|p| p[0].kind == T::Ident && p[0].text != "const").map(|p| &p[0]).collect();
    let mut fields = Vec::new();
    for (n, field) in list.iter().enumerate() {
        if field.iter().enumerate().any(|(k, t)| is(field, k + 1, "::") && types.iter().any(|p| p.text == t.text)) {
            return None; // a `T::Item` has to be Clone as well
        }
        let mut k = 0;
        while is(field, k, "#") {
            k = group_end(field, k + 1);
        }
        let k = visibility(field, k).1;
        fields.push(if round { Tok { kind: T::Int, text: n.to_string(), ..field[k].clone() } } else { field[k].clone() });
    }
    Some(Shape { name: toks[it.name].clone(), params, promises, fields, round })
}

// `#[derive(what)]` on the struct that `item` is.
pub fn derived(item: &Vec<Tok>, what: &str, krate: usize) -> Option<Vec<Tok>> {
    let s = shape(item)?;
    let line = s.name.line;
    let f: Vec<&str> = s.fields.iter().map(|f| f.text.as_str()).collect();
    let name = s.name.text.as_str();
    let new = |value: &dyn Fn(&str) -> String| {
        let list: Vec<String> = f.iter().map(|f| if s.round { value(f) } else { format!("{}: {}", f, value(f)) }).collect();
        if f.is_empty() { name.to_string() } else if s.round { format!("{}({})", name, list.join(", ")) } else { format!("{} {{ {} }}", name, list.join(", ")) }
    };
    let steps = |path: &str, on: &str, equal: &str| {
        let each: String = f.iter().map(|f| format!("match {}(&self.{}, &other.{}) {{ {} => {{}} x => return x }} ", path, f, f, equal)).collect();
        format!("{}{}", each, on)
    };
    let (path, body) = match what {
        "Clone" => ("clone::Clone", format!("fn clone(&self) -> Self {{ {} }}", new(&|f| format!("::std::clone::Clone::clone(&self.{})", f)))),
        "Copy" => ("marker::Copy", String::new()),
        "Eq" => ("cmp::Eq", String::new()),
        "Default" => ("default::Default", format!("fn default() -> Self {{ {} }}", new(&|_| "::std::default::Default::default()".to_string()))),
        "PartialEq" => {
            let all: Vec<String> = f.iter().map(|f| format!("self.{} == other.{}", f, f)).collect();
            ("cmp::PartialEq", format!("fn eq(&self, other: &Self) -> bool {{ {} }}", if all.is_empty() { "true".to_string() } else { all.join(" && ") }))
        }
        "PartialOrd" => {
            let equal = "::std::option::Option::Some(::std::cmp::Ordering::Equal)";
            ("cmp::PartialOrd", format!("fn partial_cmp(&self, other: &Self) -> ::std::option::Option<::std::cmp::Ordering> {{ {} }}", steps("::std::cmp::PartialOrd::partial_cmp", equal, equal)))
        }
        "Ord" => {
            let equal = "::std::cmp::Ordering::Equal";
            ("cmp::Ord", format!("fn cmp(&self, other: &Self) -> ::std::cmp::Ordering {{ {} }}", steps("::std::cmp::Ord::cmp", equal, equal)))
        }
        "Hash" => {
            let all: String = f.iter().map(|f| format!("::std::hash::Hash::hash(&self.{}, state); ", f)).collect();
            ("hash::Hash", format!("fn hash<H__: ::std::hash::Hasher>(&self, state: &mut H__) {{ {} }}", all))
        }
        "Debug" => {
            let plain = name.strip_prefix("r#").unwrap_or(name);
            let all: String = f.iter().map(|f| if s.round { format!(".field(&&self.{})", f) } else { format!(".field(\"{}\", &&self.{})", f.strip_prefix("r#").unwrap_or(f), f) }).collect();
            let text = if f.is_empty() { format!("f.write_str(\"{}\")", plain) } else { format!("f.debug_{}(\"{}\"){}.finish()", if s.round { "tuple" } else { "struct" }, plain, all) };
            ("fmt::Debug", format!("fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {{ {} }}", text))
        }
        _ => return None,
    };
    let read = |text: &str| -> Vec<Tok> { lex(text, krate, line).into_iter().filter(|t| t.kind != T::Eof).collect() };
    let mut out = read("impl <");
    for p in &s.params {
        out.extend(p.iter().cloned());
        out.extend(read(","));
    }
    out.extend(read(&format!("> ::std::{} for", path)));
    out.push(s.name.clone());
    out.extend(read("<"));
    for p in &s.params {
        out.push(p[if is(p, 0, "const") { 1 } else { 0 }].clone());
        out.extend(read(","));
    }
    out.extend(read("> where"));
    out.extend(s.promises.iter().cloned());
    if s.promises.last().is_some_and(|t| t.text != ",") {
        out.extend(read(","));
    }
    for p in s.params.iter().filter(|p| p[0].kind == T::Ident && p[0].text != "const") {
        out.push(p[0].clone());
        out.extend(read(&format!(": ::std::{},", path)));
    }
    out.extend(read(&format!("{{ {} }}", body)));
    Some(out)
}
