"""Formatting: fill, alignment, signs, width and precision, also from arguments (`{:>1$.*}`), on numbers, texts, floats and what a program
prints itself; Debug of nested values with every flag, `{:#?}` included; and impls that use all of `Formatter`.
"""
import random

HEAD = '''#![allow(warnings)]
use std::{cell::{Cell, RefCell}, cmp::{Ordering, Reverse}, collections::*, fmt::{self, Binary, Debug, Display, LowerExp, LowerHex, Octal, UpperHex, Write as _}, marker::PhantomData, num::*, rc::Rc, time::Duration, net::*, path::Path, sync::{Arc, Mutex}, borrow::Cow, ops::{Bound, ControlFlow}, task::Poll};
#[derive(Debug, Clone, Default)] struct Unit; #[derive(Debug, Clone)] struct Tup(i32, f64); #[derive(Debug, Clone)] struct One<T>(T);
#[derive(Debug, Clone)] struct St<T> { id: i32, name: &'static str, v: T, r#type: Option<Box<St<T>>> } #[derive(Debug, Clone)] struct Empty {}
#[derive(Debug, Clone)] enum En<T> { Nil, Val(T), Two(T, u8), Rec { a: T, b: Vec<T> } } #[derive(Debug, Clone, Copy)] #[repr(u8)] enum Co { Red = 1, Green }
struct Wr(i32); impl Display for Wr { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "<{}>", self.0) } } impl Debug for Wr { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "Wr\\n[{:?}]", self.0) } }
struct Pd(&'static str); impl Display for Pd { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.pad(self.0) } } impl Debug for Pd { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { Debug::fmt(self.0, f) } }
struct De(f64); impl Display for De { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { Display::fmt(&self.0, f)?; f.write_str("%") } } impl Debug for De { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.debug_tuple("De").field(&self.0).field(&format_args!("{:.1}", self.0)).finish() } }
impl LowerExp for De { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { LowerExp::fmt(&self.0, f) } }
struct In(bool, &'static str, &'static str); impl Display for In { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.pad_integral(self.0, self.1, self.2) } } impl LowerHex for In { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { LowerHex::fmt(&(self.2.len() as u32 * 77), f) } }
struct Fl; impl Display for Fl { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "[{:?} {:?} {:?} {} {} {} {}]", f.width(), f.precision(), f.fill(), f.alternate(), f.sign_plus(), f.sign_minus(), f.sign_aware_zero_pad())?; match f.align() { Some(fmt::Alignment::Left) => f.write_char('l'), Some(fmt::Alignment::Right) => f.write_str("r"), Some(fmt::Alignment::Center) => f.write_str("c"), None => Ok(()) } } } impl Debug for Fl { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { Display::fmt(self, f) } }
struct Bu<T>(T, u8); impl<T: Debug> Debug for Bu<T> { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { match self.1 {
  0 => f.debug_struct("Bu").field("x", &self.0).field("y", &Fl).finish(), 1 => f.debug_struct("Bu").field("x", &self.0).finish_non_exhaustive(), 2 => f.debug_list().entry(&self.0).entries([1, 2]).finish(), 3 => f.debug_map().entry(&"k", &self.0).key(&7).value(&Wr(3)).finish(),
  4 => f.debug_set().entry(&self.0).entry(&Wr(1)).finish(), 5 => f.debug_tuple("").field(&self.0).finish(), 6 => f.debug_struct("E").finish(), 7 => f.debug_map().entries([(1, "a"), (2, "b\\n")]).finish(), 8 => f.debug_struct("N").finish_non_exhaustive(), 9 => f.debug_list().finish(), _ => { f.write_str("~")?; self.0.fmt(f) } } } }
struct Mu(Vec<Vec<i32>>); impl Display for Mu { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { for (i, r) in self.0.iter().enumerate() { if i > 0 { writeln!(f)?; } for x in r { if let Some(w) = f.width() { write!(f, "{x:>w$}")?; } else { write!(f, "{x} ")?; } } } if f.alternate() { write!(f, "\\n--")?; } Ok(()) } }
fn du(s: u64, n: u32) -> Duration { Duration::new(s, n) }
'''

INTS = {"i8": 8, "u8": 8, "i16": 16, "u16": 16, "i32": 32, "u32": 32, "i64": 64, "u64": 64, "i128": 128, "u128": 128, "isize": 64, "usize": 64}
FLOATS = ["0.0", "-0.0", "1.0", "-1.5", "0.1", "0.5", "1.5", "2.5", "1e21", "1e16", "1e15", "123456789.125", "1e-7", "0.00001", "9.995", "0.05", "99.99", "1e300", "1e-300", "f64::MAX", "f64::MIN_POSITIVE", "f64::EPSILON", "f64::NAN", "f64::INFINITY", "f64::NEG_INFINITY", "5e-324", "0.3", "1234.5678", "-0.4", "1e2", "12345678901234567.0", "0.999", "9.5", "10.5", "-99999.5"]
STRS = ['""', '"a"', '"hello"', '"héé"', '"a\\tb\\n"', '"q\\"q\'"', '"\\u{1f600}x"', '"\\0\\u{7f}\\r"', '"\\\\"', '"e\\u{301}"', '"日本"', '"\\u{200b}|\\u{a0}"', '"line\\nline2"', '"\\u{feff}"', '"long text that is wide"']
CHARS = ["'a'", "'\\n'", "'\\''", "'\"'", "'é'", "'\\u{301}'", "'\\0'", "'日'", "'\\u{1f600}'", "' '", "'\\\\'", "'\\u{200b}'"]


class Formats:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.hexes = s.r.random() < .5 # (`{:x?}` of signed numbers of several sizes in one program is refused)

    def c(s, *a): return s.r.choice(a)

    def int(s):
        t = s.r.choice([t for t in INTS if not s.hexes or t[0] == "u" or t == "i32"])
        b = INTS[t]
        lo, hi = (-(1 << b - 1), (1 << b - 1) - 1) if t[0] == "i" else (0, (1 << b) - 1)
        n = s.c(0, 1, 7, 9, 10, 99, 100, 42, hi, lo, hi - 1, s.r.randint(lo, hi), s.r.randint(max(lo, -1000), min(hi, 1000)))
        if n == lo and n < 0: return f"{t}::MIN", t
        return (f"({n}{t})" if n < 0 else f"{n}{t}"), t

    # A value: its text, and what it can be printed as.
    def value(s, d=2):
        k = s.r.randrange(17)
        if k < 4: return s.int()[0], "int"
        if k < 7: return (f"({s.r.choice([x for x in FLOATS if '::' not in x and 'e' not in x])}f32)" if s.r.random() < .3 else f"({s.fl()})"), "float"
        if k < 9: return s.r.choice(STRS) + s.c("", "", ".to_string()"), "text"
        if k == 9: return s.r.choice(CHARS), "text"
        if k == 10: return s.c("true", "false"), "text"
        if k == 11: return s.c("Wr(5)", "Pd(\"pad\")", "Pd(\"é\")", "Fl", "Fl", "Pd(\"long pad\")"), "own"
        if k == 12: return s.c("De(2.25)", "De(-0.5)", "De(1e10)"), "dexp"
        if k == 13: return s.c("In(true, \"0x\", \"ff\")", "In(false, \"\", \"12\")", "In(false, \"#\", \"7\")"), "in"
        if k == 14 and s.r.random() < .2: return s.c("'x'.to_uppercase()", "'\\n'.escape_default()", "\"a\\tb\".escape_debug()", "\"é\".escape_unicode()"), "shown"
        if k == 14: return s.std(), "both"
        return s.nested(d), "debug"

    def fl(s): return s.r.choice(FLOATS) if s.r.random() < .8 else repr(s.c(1, 10, 1e5, 1e-3) * s.r.random())

    # Of std, with a Display and a Debug.
    def std(s):
        return s.c("Ipv4Addr::new(127, 0, 0, 1)", "Ipv6Addr::LOCALHOST", "Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 1, 0, 0, 1)", "SocketAddrV4::new(Ipv4Addr::new(1, 2, 3, 4), 80)", "\"[::1]:8080\".parse::<SocketAddr>().unwrap()", "IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8))",
                   "\"x\".parse::<i32>().unwrap_err()", "\"\".parse::<u8>().unwrap_err()", "\"x\".parse::<f64>().unwrap_err()", "\"300\".parse::<u8>().unwrap_err()", "\"ab\".parse::<char>().unwrap_err()", "\"maybe\".parse::<bool>().unwrap_err()", "u8::try_from(300).unwrap_err()", "std::str::from_utf8(&[65, 255]).unwrap_err()", "String::from_utf8(vec![240]).unwrap_err()",
                   "NonZeroU8::new(5).unwrap()", "Wrapping(-3)", "Rc::new(5)", "Box::new(\"bx\")", "Arc::new(1.5)", "Cow::Borrowed(\"cow\")", "Cow::<str>::Owned(\"own\".to_string())", "fmt::Error", "&&7", "Path::new(\"/a b/c\").display()", "Saturating(9u8)", "char::from_u32(0xD800).ok_or(5).unwrap_err()")

    def nested(s, d):
        if d <= 0: return s.c(s.int()[0], f"({s.fl()})", s.r.choice(STRS), s.r.choice(CHARS), "Unit", "()", "Wr(2)", "Fl")
        n = lambda: s.nested(d - 1)
        same = s.nested(0)
        return s.c(f"Some({n()})", "None::<i32>", f"One({n()})", f"({n()}, {n()})", f"({n()},)", f"vec![{same}, {same}]", "Vec::<i32>::new()", f"[{same}; {s.c(0, 1, 3)}]", f"St {{ id: {s.r.randrange(99)}, name: {s.r.choice(STRS)}, v: {same}, r#type: None }}", f"St {{ id: -1, name: \"o\", v: {same}, r#type: Some(Box::new(St {{ id: 2, name: \"i\", v: {same}, r#type: None }})) }}",
                   f"En::Val({n()})", f"En::Two({same}, 3)", f"En::Rec {{ a: {same}, b: vec![{same}] }}", "En::<u8>::Nil", "Tup(3, 0.5)", "Unit", "Empty {}", "Co::Green", f"Bu({n()}, {s.r.randrange(11)})", f"Bu({n()}, {s.r.randrange(11)})", f"BTreeMap::from([(1, {same}), (2, {same})])", "BTreeMap::<i32, i32>::new()", f"BTreeSet::from([3, 1, 2])", f"HashMap::from([(\"k\", {same})])", "HashSet::from(['c'])", f"VecDeque::from([{same}])",
                   f"Ok::<_, ()>({n()})", "Err::<(), _>(\"e\")", f"Rc::new({n()})", f"Cell::new({s.int()[0]})", f"RefCell::new({n()})", f"Mutex::new({s.int()[0]})", "1..5", "..=7", "2..", "..", f"({s.fl()})..=2.0", "'a'..'c'", f"du({s.c(0, 1, 75, 3600)}, {s.c(0, 1, 1500, 2_000_000, 123_456_789, 999_999_999, 500_000_000)})", "du(0, 999_999_999)", "PhantomData::<Vec<i32>>", "Ordering::Less", f"Reverse({n()})", f"Box::new({n()})", f"&{n()}",
                   f"Bound::Included({s.int()[0]})", f"ControlFlow::<i32, _>::Continue({same})", f"Poll::Ready({n()})", "Poll::<i32>::Pending", s.std(), "\"a b\".split(' ').collect::<Vec<_>>()", "&[1u8, 200][..]", "b\"by\\n\"", f"LinkedList::from([{same}])", f"BinaryHeap::from([1])", "Path::new(\"a\\n\")", "format_args!(\"<{}>\", 1)", "Wrapping(5u8)", "std::any::type_name::<i32>()")

    # `:>+#08.3x?`, for what it is used on. `ws` and `ps`: ways to say a width and a precision.
    def spec(s, kind, ws, ps):
        t = {"int": ["", "", "", "x", "X", "o", "b", "e", "E", "?", "x?", "X?"], "float": ["", "", "", "?", "e", "E"], "text": ["", "", "?"], "own": ["", "", "?"], "shown": [""], "dexp": ["", "e", "?"], "in": ["", "x"], "both": ["", "?"], "debug": ["?", "?", "?", "x?", "X?"]}[kind]
        if not s.hexes: t = [x for x in t if x not in ("x?", "X?")]
        fill = s.c("", "", "", "*", " ", "é", "0", "-", "+", "#", "日", "<", "{") if s.r.random() < .6 else ""
        fill = "" if fill == "{" else fill
        align = s.c("<", ">", "^") if fill or s.r.random() < .5 else ""
        out = fill + align + s.c("", "", "+", "+", "-") * (s.r.random() < .5) + s.c("", "#") * (s.r.random() < .7) + s.c("", "0") * (s.r.random() < .5)
        if s.r.random() < .6: out += s.r.choice(ws)
        if s.r.random() < .4 and not (kind == "text" and False): out += "." + s.r.choice(ps)
        return out + s.r.choice(t)

    def line(s, i):
        k = s.r.randrange(10)
        v, kind = s.value()
        W, P = [str(s.r.randrange(1, 30)) for _ in range(3)], [str(s.r.randrange(0, 9)) for _ in range(3)] + ["0", "1", "20"]
        if k < 5: # one value, many ways
            fs = [s.spec(kind, W, P) for _ in range(s.r.randrange(1, 4))]
            x = f"let x = {v}; "
            return x + " ".join(s.c(f'println!("{{:{f}}}|", x);', f'println!("|{{x:{f}}}|");', f'println!("{{}}", format!("{{0:{f}}}/{{0:{f}}}", x));', f'let mut o = String::new(); write!(o, "{{:{f}}}", &x).unwrap(); println!("{{o}}|{{}}", o.len());') for f in fs)
        if k < 8: # several, with width and precision among them
            v2, kind2 = s.value(1)
            w, p = s.r.randrange(0, 25), s.r.randrange(0, 7)
            n = s.r.randrange(7)
            f = lambda kd, a, b: s.spec(kd, a, b)
            if n == 0: return f'println!("{{:{f(kind, ["2$"], P)}}}|{{:{f(kind2, ["2$"], ["3$"])}}}|{{}}{{}}", {v}, {v2}, {w}usize, {p}usize);'
            if n == 1: return f'let (w, p) = ({w}, {p}); println!("{{:{f(kind, ["w$"], ["p$"])}}}|{{1:{f(kind2, ["w$", "9"], ["p$"])}}}|{{w}}{{p}}", {v}, {v2});'
            if n == 2: return f'println!("{{a:{f(kind, ["w$"], ["p$"])}}}|{{:{f(kind2, ["w$"], ["p$"])}}}|{{w:>3}}{{p}}", {v2}, a = {v}, w = {w}, p = {p});'
            if n == 3: return f'println!("{{:{f(kind, W, ["0"]).replace(".0", ".*") if False else ">" + str(w) + ".*" + s.c("", "") }{"" if kind != "debug" else "?"}}}|{{:{f(kind2, W, P)}}}", {p}, {v}, {v2});'
            if n == 4: return f'let x = {v}; let s = format!("{{x:{f(kind, W, P)}}}"); println!("{{s:>{w}}}|{{s:.{p}}}|{{s:?}}");'
            if n == 5: return f'println!("{{}}", format_args!("{{:{f(kind, W, P)}}}{{{{}}}} {{:{f(kind2, W, P)}}}", {v}, {v2}));'
            return f'println!("{{1:{f(kind2, ["2$"], P)}}} {{0:{f(kind, ["2$"], P)}}} {{1:{f(kind2, W, P)}}} {{{{{{2}}}}}}", {v}, {v2}, {w});'
        if k == 9 and s.r.random() < .3: return f'let m = Mu(vec![vec![1, 22], vec![333]]); println!("{{m:{s.c("", "#", "5", "#4", ">6")}}}|{{}}", m);'
        if k == 8 and kind in ("int", "float", "text", "own", "both", "dexp", "in"): return f'let x = {v}; println!("{{}}|{{}}", x.to_string(), x.to_string().len());' + (f' println!("{{:>{s.r.randrange(30)}}}", format!("{{x:#?}}"));' if kind not in ("in",) else "")
        t = s.nested(3)
        return f'let x = {t}; println!("{{x:?}}"); println!("{{x:#?}}"); println!("{{:{s.spec("debug", W, P)}}}", &x);'

    def prog(s):
        out = [HEAD]
        n = 30
        for i in range(n): out.append(f"fn f{i}() {{ {s.line(i)} }}\n")
        out.append("fn main() {\n" + "".join(f'  print!("f{i}: "); f{i}(); println!();\n' for i in range(n)) + "}\n")
        return "".join(out)
