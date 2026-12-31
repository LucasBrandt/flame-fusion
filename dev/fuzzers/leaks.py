"""What rustc takes for empty and so does not drop: variables that are written through a raw pointer after a pattern has asked which variant
is in there, or after a part has moved away (src/leaks.rs). `let else`, guards, several variants at once, loops, early returns, panics. A third of the
programs have no pointers: there the order in which an array goes shows what was asked first (src/questions.rs).

All of it is defined: whoever writes takes the pointer that was made first, and nothing that has moved away is read.
"""
import random, re

HEAD = '''#![allow(warnings)]
use std::ptr;
struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } } fn d(n: i32) -> D { D(n) }
struct M(i32);
type T2 = (D, D); enum E { One(D), Two(D, D), In(Option<(D, D)>), Num(i32, D), Tag(M, D), Rec { x: D, y: Option<D> }, No } struct P { a: Option<D>, b: E, c: D } type O = Option<(D, D)>; type R = Result<(D, D), E>; type B = Box<Option<(D, D)>>; type Q = (Option<(D, D)>, E); type A = [Option<D>; 2]; type OE = Option<E>; type A3 = [Option<D>; 3]; type AE = [E; 2]; type AN = ([Option<D>; 2], i32); type AO = [Option<(D, D)>; 2];
fn boom(c: bool) { if c { panic!("boom") } } fn see<T>(_: &T) { print!("s "); } fn touch<T>(_: &mut T) { print!("t "); } fn yes(c: bool) -> bool { print!("? "); c } fn end<T>(x: T) { print!("end "); } fn raw<T>(x: &mut T) -> *mut T { x }
'''


class Leaks:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.k = 0
        s.names = 0
        s.safe = s.yes(.35)

    def c(s, *a): return s.r.choice(a)
    def yes(s, p): return s.r.random() < p
    def num(s): s.k += 1; return s.k
    def new(s): return f"d({s.num()})"
    def cond(s): return s.c("t % 2 == 0", "t % 3 == 0", "t > 2", "t < 4", "t == 1", "t & 2 == 0", "yes(t > 3)")

    def val(s, ty):
        two = lambda: f"({s.new()}, {s.new()})"
        if ty == "T2": return two()
        if ty == "O": return s.c("None", f"Some({two()})")
        if ty == "OE": return s.c("None", f"Some({s.val('E')})", f"Some({s.val('E')})")
        if ty == "E": return s.c("E::No", f"E::One({s.new()})", f"E::Two({s.new()}, {s.new()})", f"E::In({s.val('O')})", f"E::Num({s.r.randrange(3)}, {s.new()})", f"E::Tag(M(1), {s.new()})", f"E::Rec {{ x: {s.new()}, y: {s.c('None', f'Some({s.new()})')} }}")
        if ty == "P": return f"P {{ a: {s.c('None', f'Some({s.new()})')}, b: {s.val('E')}, c: {s.new()} }}"
        if ty == "R": return s.c(f"Ok({two()})", f"Err({s.val('E')})")
        if ty == "B": return f"Box::new({s.val('O')})"
        if ty == "Q": return f"({s.val('O')}, {s.val('E')})"
        if ty == "A": return f"[{s.c('None', f'Some({s.new()})')}, {s.c('None', f'Some({s.new()})')}]"

        if ty == "A3": return f"[{s.val('OD')}, {s.val('OD')}, {s.val('OD')}]"
        if ty == "OD": return s.c("None", f"Some({s.new()})", f"Some({s.new()})")
        if ty == "AE": return f"[{s.val('E')}, {s.val('E')}]"
        if ty == "AN": return f"({s.val('A')}, {s.c(0, 1, 2, 5)})"
        if ty == "AO": return f"[{s.val('O')}, {s.val('O')}]"

    # A pattern, which moves something or only looks.
    def leaf(s, moves):
        if moves and s.yes(.5): s.names += 1; s.bound.append(f"_v{s.names}"); return s.bound[-1]
        if s.yes(.08): s.names += 1; return f"ref _r{s.names}"
        return "_"

    def pat(s, ty, moves, deep=0):
        l = lambda: s.leaf(moves)
        if deep and s.yes(.25): return l()
        if deep and not moves and s.yes(.12): return s.either(ty)
        if ty == "T2": return f"({l()}, {l()})"
        if ty == "A3": return s.c(f"[{s.pat('OD', moves, 1)}, {s.pat('OD', moves, 1)}, {s.pat('OD', moves, 1)}]", f"[{s.pat('OD', moves, 1)}, ..]", f"[.., {s.pat('OD', moves, 1)}]", f"[{s.pat('OD', moves, 1)}, .., {s.pat('OD', moves, 1)}]")
        if ty == "AE": return f"[{s.pat('E', moves, 1)}, {s.pat('E', moves, 1)}]"
        if ty == "AO": return f"[{s.pat('O', moves, 1)}, {s.pat('O', moves, 1)}]"
        if ty == "AN": return f"({s.pat('A', moves, 1)}, {s.c('_', '_', '0', '1', '2', '0..=1', '1..', '2 | 5', '..2')})"
        if ty == "O": return s.c("None", f"Some({s.pat('T2', moves, 1)})", f"Some({s.pat('T2', moves, 1)})")
        if ty == "OD": return s.c("None", f"Some({l()})")
        if ty == "OE": return s.c("None", f"Some({s.pat('E', moves, 1)})", f"Some({s.pat('E', moves, 1)})")
        if ty == "E":
            if not moves and s.yes(.1): return s.c("E::One(_) | E::Two(..)", "E::No | E::In(_)", "E::Rec { .. } | E::Num(0, _)", "E::In(None) | E::No")
            return s.c("E::No", f"E::One({l()})", f"E::Two({l()}, {l()})", f"E::Two({l()}, {l()})", f"E::In({s.pat('O', moves, 1)})", f"E::Num({s.c('0', '1', '_', '0 | 2', '1..=2')}, {l()})", f"E::Tag({l()}, {l()})", f"E::Rec {{ x: {l()}, y: {s.pat('OD', moves, 1)} }}", f"E::Rec {{ y: {s.pat('OD', moves, 1)}, .. }}")
        if ty == "P": return s.c(f"P {{ a: {s.pat('OD', moves, 1)}, .. }}", f"P {{ b: {s.pat('E', moves, 1)}, .. }}", f"P {{ a: {s.pat('OD', moves, 1)}, b: {s.pat('E', moves, 1)}, c: {l()} }}")
        if ty == "R": return s.c(f"Ok({s.pat('T2', moves, 1)})", f"Err({s.pat('E', moves, 1)})")
        if ty == "Q": return f"({s.pat('O', moves, 1)}, {s.pat('E', moves, 1)})"
        if ty == "A": return f"[{s.pat('OD', moves, 1)}, {s.pat('OD', moves, 1)}]"

    def either(s, ty): # (without variables: they would have to be the same on both sides)
        both = " | ".join(s.pat(ty, False) for _ in range(s.c(2, 2, 3)))
        return "(" + re.sub(r"ref _r\d+", "_", both) + ")"

    # Some place in the variable, and its type.
    def place(s, ty):
        if ty == "B": return "*v", "O"
        if ty == "P" and s.yes(.6): return s.c(("v.a", "OD"), ("v.b", "E"))
        if ty == "Q" and s.yes(.6): return s.c(("v.0", "O"), ("v.1", "E"))
        return "v", ty

    def matching(s, ty, moves):
        at, of = s.place(ty)
        s.bound = []
        body = lambda: s.after(moves)
        k = s.r.randrange(10)
        if k < 3: p = s.pat(of, moves); return f"if let {p} = {at} {{ {body()} }}" + (f" else {{ {s.few(1)} }}" if s.yes(.4) else "")
        if k == 3 and not moves: p = s.pat(of, False); return f"let ({p}) = {at} else {{ return {s.c('', '', 'boom(true)')} }};"
        if k == 4 and not moves: return f"if {s.cond()} && let ({s.pat(of, False)}) = {at} {{ {body()} }}"
        arms = []
        for _ in range(s.c(1, 1, 2, 2, 3)):
            s.bound = []
            p = s.pat(of, moves)
            arms.append(f"{p}{f' if {s.cond()}' if s.yes(.25) else ''} => {{ {body()} }}")
        return f"match {at} {{ {' '.join(arms)} _ => {{ {s.few(1) if s.yes(.4) else ''} }} }}"

    def after(s, moves):
        out = s.few(1, not moves) if s.yes(.4) else ""
        return out + s.c("", "", "", "", " return;", ' print!("in ");', f" boom({s.cond()});", " continue;" if s.loops else "", " break;" if s.loops else "")

    def few(s, deep, whole=True): return " ".join(s.st(deep, whole) for _ in range(s.c(1, 1, 2)))

    def st(s, deep, whole=True):
        ty = s.ty
        if not whole: return s.c('print!("- ");', f"boom({s.cond()});", f"let _w{s.num()} = {s.new()};", f"see(&{s.new()});")
        k = s.r.randrange(24)
        if s.safe and k < 6: k = s.c(6, 6, 9, 12, 20)
        if k == 7 and s.safe: return s.c("touch(&mut v);", "see(&v);", "let q = &v;")
        if k < 5: return f"unsafe {{ ptr::write(p, {s.val(ty)}); }}"
        if k == 5: return f"unsafe {{ *p = {s.val(ty)}; }}"
        if k == 6: return f"v = {s.val(ty)};"
        if k == 7: return s.c("let q = &mut v;", "touch(&mut v);", "let q = &raw mut v;", "see(&v);", "{ let f = || { touch(&mut v); }; }", "let q = &v;")
        if k == 8: return f"boom({s.cond()});"
        if k == 9: return f"if {s.cond()} {{ return; }}"
        if k == 10: return s.c('print!("- ");', f"let _w{s.num()} = {s.new()};")
        if deep > 2 or k > 18: return s.matching(ty, False)
        if k < 13: return f"if {s.cond()} {{ {s.few(deep + 1)} }}" + (f" else {{ {s.few(deep + 1)} }}" if s.yes(.5) else "")
        if k == 13:
            s.loops += 1
            out = f"for t in 0..{s.c(1, 2, 3)} {{ {s.few(deep + 1)} if {s.cond()} {{ {s.c('break', 'continue')}; }} {s.few(deep + 1)} }}"
            s.loops -= 1
            return out
        return s.matching(ty, False)

    def fn(s, i):
        s.loops = 0
        s.ty = s.c("O", "O", "E", "E", "P", "R", "B", "Q", "OE", "OE", "A", "A3", "AE", "AN", "AO") if not s.safe else s.c("A", "A", "A3", "AE", "AE", "AN", "AO", "Q")
        out = [f"let mut v: {s.ty} = {s.val(s.ty)};"] + [f"let p: *mut {s.ty} = {s.c('&mut v', '&raw mut v', 'raw(&mut v)')};"] * (not s.safe)
        if s.yes(.2): out.insert(1, 'print!("now ");')
        out += [s.st(0) for _ in range(s.r.randrange(2, 6))]
        last = s.matching(s.ty, True)
        if s.yes(.2): last = f"if {s.cond()} {{ {last} }}"
        out.append(last)
        if s.yes(.2): out.append(f"v = {s.val(s.ty)};")
        if s.yes(.3): out.append(s.c('print!("last ");', f"boom({s.cond()});", s.new() + ";"))
        return f"fn f{i}(t: i32) {{ {' '.join(out)} }}"

    def prog(s):
        many = 24
        fns = "\n".join(s.fn(i) for i in range(many))
        return "// edition: 2024\n" + HEAD + fns + "\nfn main() {\n    std::panic::set_hook(Box::new(|_| print!(\"! \")));\n    let all: [fn(i32); " + str(many) + "] = [" + ", ".join(f"f{i}" for i in range(many)) + "];\n    for (i, f) in all.iter().enumerate() { for t in 0..6 { print!(\"{i} {t}: \"); println!(\"{}\", std::panic::catch_unwind(move || f(t)).is_ok()); } }\n}\n"
