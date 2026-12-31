"""Which rule of a `macro_rules!` is taken: fragments of every kind, whole, cut short, with anything after them, or passed on by another macro.

Each line prints which rule it was, what the fragment took and which tokens it left. White space counts, but a new line is as good as a
blank: where rustc breaks a line that got too long is not what this is about.
"""
import random

TYPES = "{} [] , => : = > ; | as where".split()
AFTER = {"expr": "=> , ;".split(), "expr_2021": "=> , ;".split(), "stmt": "=> , ;".split(), "ty": TYPES, "path": TYPES, "pat": "=> , = if in".split(),
         "pat_param": "=> , = | if in".split(), "vis": [",", "T", "::", "<", "()", "&", "fn"]}
KINDS = ["expr", "expr_2021", "stmt", "ty", "path", "pat", "pat_param", "vis", "item", "block", "meta", "literal", "lifetime", "ident", "tt"]
TOKENS = """a + += = == => : :: , ; 1 "s" 'a < > >> >= >>= << & && | || . .. ..= -> <- as where if in ! ? {} {x} () (a) [] [a] for else fn _ * - #
            T dyn impl mut const @ await async try gen box self % ^ ... auto union""".split()


def rules(kind):
    rest = "$(, stringify!($r), \"~\")*"
    out = [f'($x:{kind}) => {{ concat!("whole ", stringify!($x)) }};']
    if kind not in AFTER:
        out.append(f'($x:{kind} $($r:tt)+) => {{ concat!("some ", stringify!($x), " ## " {rest.replace("*", "+")}) }};')
    for w in AFTER.get(kind, []):
        if w in ("{}", "[]", "()"):
            out.append(f'($x:{kind} {w[0]} $($q:tt)* {w[1]} $($r:tt)*) => {{ concat!("{w} ", stringify!($x), " ## " {rest.replace("$r", "$q")}, "# " {rest}) }};')
        else:
            out.append(f'($x:{kind} {w} $($r:tt)*) => {{ concat!("{w} ", stringify!($x), " ## " {rest}) }};')
    out.append(f'($($r:tt)*) => {{ concat!("none " {rest}) }};')
    return f"macro_rules! m_{kind} {{ {' '.join(out)} }}\n"


class Fragments:
    def __init__(s, seed): s.r = random.Random(seed); s.edition = s.r.choice([2015, 2018, 2021, 2021, 2024, 2024])
    def c(s, *a): return s.r.choice(a)
    def yes(s, p): return s.r.random() < p
    def many(s, f, n): return " , ".join(f() for _ in range(s.r.randrange(n + 1)))

    def args(s, d):
        one = lambda: s.c(*[s.ty(d - 1)] * 4, "'a", "3", "{ N }", "-1", "Item = " + s.ty(d - 1), "Item : " + s.bounds(d - 1), "Item<u8> = " + s.ty(d - 1), "Item::<'a> : " + s.bounds(d - 1), "Item<>: " + s.bounds(0))
        return s.c("< ", "::< ", "<") + s.many(one, 2) + s.c(" >", ">")

    def path(s, d, typed=True):
        out = s.c("", "", "", ":: ", "::") + s.c("a", "T", "Vec", "self", "Self", "crate", "super", "r#fn", "Fn", "union", "auto")
        for _ in range(s.c(0, 0, 1, 2)):
            out += s.c("::", " :: ") + s.c("b", "B", "Item")
            if d > 0 and s.yes(.3): out += s.args(d) if typed else "::" + s.args(d).lstrip(":")
        if typed and d > 0 and s.yes(.4): out += s.args(d)
        if typed and d > 0 and s.yes(.15): out += f"({s.many(lambda: s.ty(d - 1), 2)})" + s.c("", " -> " + s.ty(d - 1), "->u8")
        return out

    def bounds(s, d):
        one = lambda: s.c(s.path(d), s.path(d), "'a", "?Sized", "for<'a> " + s.path(d), f"({s.path(d)})")
        return s.c("+", " + ").join(one() for _ in range(s.c(1, 1, 2, 3)))

    def ty(s, d):
        if d <= 0 or s.yes(.3): return s.path(max(d, 0))
        t = lambda: s.ty(d - 1)
        return s.c(lambda: "&" + t(), lambda: "&'a mut " + t(), lambda: "&&" + t(), lambda: "*const " + t(), lambda: f"[{t()}]", lambda: f"[{t()} ; 3]", lambda: f"({s.many(t, 3)}{s.c('', ' ,')})", lambda: "!", lambda: "_",
                   lambda: f"fn({s.many(lambda: s.c('', 'x : ', '_: ') + t(), 2)})" + s.c("", " -> " + t()), lambda: "dyn " + s.bounds(d - 1), lambda: "impl " + s.bounds(d - 1), lambda: "for<'a> fn(&'a u8)", lambda: 'unsafe extern "C" fn()',
                   lambda: f"< {t()} as {s.path(d - 1)}" + s.c(" >::Item", ">::Item<u8>", " > :: Item") + s.c("", s.args(1)), lambda: f"<{t()}>::X", lambda: "m!(a)", lambda: s.path(d) + " + " + s.bounds(d - 1), lambda: "'a + " + s.bounds(d - 1))()

    def attrs(s):
        one = lambda: s.c("#[a]", "#[a]", "#[allow(b)]", "#[allow(b)]", "#[inline]", "#[cfg_attr(b, c)]", "#[rustfmt::skip]", "#[doc = \"d\"]", "/** d */", "#[cfg(b)]", "#[test]", "# [b = 1]")
        return " ".join(one() for _ in range(s.c(1, 1, 1, 2))) + s.c(" ", " ", "")

    def expr(s, d):
        if d > 0 and s.yes(.08): return s.attrs() + s.expr(d - 1)
        if d <= 0: return s.c("a", "1", "1.0", '"s"', "'c'", "true", "self", "x", "S", "a::b", "-1", "()", "2u8")
        e = lambda: s.expr(d - 1)
        op = [" + ", "-", " * ", " && ", "||", " == ", " < ", " > ", "<<", ">>", " | ", "&", " .. ", "..", "..=", " = ", " += ", " >>= "]
        return s.c(e, e, lambda: e() + s.c(*op) + e(), lambda: e() + s.c(*op) + e(), lambda: e() + " as " + s.ty(d - 1), lambda: f"({e()})", lambda: f"[{s.many(e, 3)}]", lambda: "&" + s.c("", "mut ", "raw const ") + e(), lambda: "!" + e(), lambda: "*" + e(),
                   lambda: f"{e()}.f({s.many(e, 2)})", lambda: e() + ".0", lambda: e() + "?", lambda: e() + ".await", lambda: f"{e()}[{e()}]", lambda: f"{s.path(1, False)}({s.many(e, 2)})", lambda: s.path(1, False), lambda: f"if {e()} {{ {e()} }}" + s.c("", " else { }"),
                   lambda: f"match {e()} {{ {s.pat(1)} => {e()} }}", lambda: f"{s.c('', 'move ', 'async ', 'async move ')}|{s.many(lambda: s.pat_one(1) + s.c('', ': u8'), 2)}| {e()}", lambda: "|| -> u8 { 1 }", lambda: f"{{ {e()} }}", lambda: "'a: loop { break 'a }",
                   lambda: "return " + s.c("", e()), lambda: "break " + s.c("", e()), lambda: ".." + s.c("", e()), lambda: e() + "..", lambda: f"S {{ x : {e()} , .. a }}", lambda: "S {}", lambda: "unsafe { a }", lambda: "const { 1 }", lambda: "async { a }", lambda: "m!(a)",
                   lambda: "m! { a }", lambda: f"if let {s.pat(1)} = {e()} {{ }}", lambda: f"while {e()} {{}}", lambda: f"for {s.pat(1)} in {e()} {{}}", lambda: "< T as X >::f" + s.c("", "(a)", "::<u8>()"), lambda: "continue", lambda: "_")()

    def pat_one(s, d):
        if d <= 0: return s.c("a", "_", "1", "A", "ref a", "mut a", "-1", "..", "'c'", '"s"', "ref mut b", "A::B", "true")
        p, q = lambda: s.pat_one(d - 1), lambda: s.pat(d - 1)
        return s.c(p, lambda: f"({s.many(q, 3)}{s.c('', ',')})", lambda: f"[{s.many(q, 3)}]", lambda: f"{s.path(1, False)}({s.many(q, 2)})", lambda: f"S {{ x , y : {q()} , .. }}", lambda: "&" + p(), lambda: "&&" + p(), lambda: "&mut " + p(), lambda: "a @ " + p(),
                   lambda: s.c("1", "a", "A", "'a'", "-1", "A::B") + s.c("..=", "..", " .. ", "...") + s.c("2", "b", "'z'", "", "-1", "B::C"), lambda: s.c("..=", "..") + s.c("2", "A"), lambda: s.path(1, False), lambda: "m!(a)", lambda: "const { 1 }", lambda: "< T as X >::C")()

    def pat(s, d): return s.c("", "", "", "| ") + " | ".join(s.pat_one(d) for _ in range(s.c(1, 1, 2, 3)))

    def stmt(s, d):
        let = lambda: s.c("", "", s.attrs()) + "let " + s.pat(d - 1) + s.c("", " : " + s.ty(d - 1)) + s.c("", " = " + s.expr(d - 1), " = a else { return }")
        return s.c(lambda: s.expr(d), lambda: s.expr(d), let, let, lambda: s.item(d), lambda: s.expr(1) + " ;", lambda: ";", lambda: s.attrs() + s.expr(d))()

    def item(s, d):
        gen = lambda: s.c("", "", "<T>", f"<'a, T: {s.bounds(1)}>", "<const N: usize>", "<T = u8>")
        where = lambda: s.c("", "", "", f" where T: {s.bounds(1)}", f" where {s.ty(1)} : {s.bounds(1)},")
        lead = s.c("", "", "", "pub ", "pub(crate) ", s.attrs(), "pub (in a::b) ")
        return lead + s.c(lambda: s.c("", "const ", "unsafe ", "async ", 'extern "C" ', "const unsafe ") + f"fn f{gen()}({s.many(lambda: s.pat_one(0) + ' : ' + s.ty(1), 2)}){s.c('', ' -> ' + s.ty(1))}{where()} {{ }}", lambda: f"struct S{gen()}" + s.c(" ;", " { }", " { x : u8 }", " ( u8 ) ;", "(pub u8, (u8,));"),
                          lambda: "enum E { A , B(u8), C = 3 }", lambda: f"const X : {s.ty(1)} = {s.expr(1)} ;", lambda: "static mut X : u8 = 1;", lambda: f"type A{gen()} = {s.ty(1)} ;", lambda: f"impl{gen()} {s.path(1)}{s.c('', ' for ' + s.ty(1))}{where()} {{ }}",
                          lambda: s.c("", "unsafe ") + f"trait X{gen()}{s.c('', ' : ' + s.bounds(1))}{where()} {{ }}", lambda: "mod a" + s.c(" ;", " { }"), lambda: "use a::{b, c as d, e::*} ;", lambda: "extern crate a ;", lambda: 'extern "C" { fn f(); }', lambda: "union U { x : u8 }", lambda: "const _ : () = { } ;")()

    def fragment(s, kind, d):
        if kind in ("expr", "expr_2021"): return s.c("", "", "", "", s.attrs()) + s.expr(d)
        if kind == "pat_param": return s.pat_one(d)
        if kind in ("ty", "path", "pat", "stmt"): return getattr(s, kind)(d)
        if kind == "item": return s.c(s.item(d), s.item(d), "m! { }", "m!( ) ;", "macro_rules! x { () => {} }")
        if kind == "vis": return s.c("", "pub", "pub(crate)", "pub (super)", "pub(in a::b)", "pub (a)", "pub (crate::a)", "pub (self, a)", "pub (self)", "pub(in a)") + s.c("", " ", " T", " ::a", " <T>")
        if kind == "meta": return s.c("a", "a::b", "::a", "unsafe(a)", "unsafe(a = 1)", "a(b)", "a[b]", "a { b }", "a = 1", 'a = "s"', "a = b!()", "a = " + s.expr(1), "self", "derive(A, B)", "a::b::c = 1", "a::b(c)")
        if kind == "literal": return s.c("1", "-1", "1.5", "-1.5", '"s"', "'c'", "true", "false", 'b"x"', 'r#"a"#', 'c"x"', "1u8", "- 1", '-"s"', "b'x'")
        if kind == "block": return s.c("{ }", "{ a ; b }", "{ } a", "unsafe { }", "{ }.b")
        if kind == "lifetime": return s.c("'a", "'static", "'_", "'a: loop { }")
        if kind == "ident": return s.c("a", "r#fn", "_", "fn", "self", "a::b")
        return s.c(s.ty(1), s.expr(1), s.pat(1), s.c(*TOKENS))

    def call(s):
        kind = s.c(*KINDS[:7], *KINDS)
        if s.yes(.35): # from one macro to the next
            of = s.c(*KINDS)
            lead, more = s.c("", "", "", "- ", "& ", "a :: ", s.attrs()), " ".join(s.c(*TOKENS) for _ in range(s.c(0, 0, 0, 1, 1, 2, 3)))
            return f"{{ macro_rules! w {{ ($x:{of}) => {{ m_{kind}!({lead}$x {more}) }} }} w!({s.fragment(of, s.c(0, 1, 1, 2))}) }}"
        out = s.fragment(kind if s.yes(.88) else s.c(*KINDS), s.c(1, 2, 2))
        if s.yes(.75): out += "".join(s.c(" ", " ", "") + s.c(*TOKENS) for _ in range(s.c(1, 1, 1, 2, 3)))
        return f"m_{kind}!({out})"

    def prog(s):
        lines = "".join(f'    println!("{i} {{}}", show({s.call()}));\n' for i in range(80))
        return f"// edition: {s.edition}\n#![allow(warnings)]\n" + "".join(map(rules, KINDS)) + "fn show(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(\" \") }\nfn main() {\n" + lines + "}\n"
