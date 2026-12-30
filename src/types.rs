// Types as they are written down in `Ty`: marks on them, names, and what is somewhere inside.
use std::collections::HashMap;

use crate::ast::*;
use crate::parser::is_binding;

// The trait of a `dyn Tr<u8, Item = T>`: `Tr<u8>`.
pub fn object_trait(t: &Ty) -> Ty {
    match strip(t) {
        Ty::Con(n, args) => Ty::Con(n.trim_start_matches("dyn ").to_string(), args.into_iter().filter(|a| !is_binding(a)).collect()),
        other => other,
    }
}

// What a Vec or a String dereferences to.
pub fn contents(t: &Ty) -> Option<Ty> {
    match t {
        Ty::Con(n, args) if n == "Vec" && !is_slice(t) => Some(slice_of(args[0].clone())),
        Ty::Con(n, _) if n == "String" => Some(con("str")),
        _ => None,
    }
}

pub fn is_int(name: &str) -> bool {
    match name {
        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" => true,
        "u8" | "u16" | "u32" | "u64" | "u128" | "usize" => true,
        _ => false,
    }
}

pub fn is_float(name: &str) -> bool {
    name == "f64" || name == "f32"
}

// A Box of a number, an enum or the like that is an object of its own in Ruby: see `Cx::exactly`. `peel` stops at
// one as it does at a `&mut`, which the generated code treats alike. Only the code generator has such types.
// (Nobody can call a type of their own that. In a `match` among other names it is written out: that is quicker as Ruby.)
pub const HELD: &str = "kept box";

pub fn is_held(t: &Ty) -> bool {
    matches!(t, Ty::Con(n, args) if n == HELD && !args.is_empty())
}

// How many of them are around something, references aside.
pub fn held_layers(t: &Ty) -> usize {
    match t {
        Ty::Ref(x) | Ty::RefMut(x) | Ty::Tag(_, x) => held_layers(x),
        Ty::Con(n, args) if n == HELD => 1 + held_layers(&args[0]),
        _ => 0,
    }
}

// The same behind references.
pub fn leads_to_held(t: &Ty) -> bool {
    is_held(unborrowed(t))
}

// As the checker calls it.
pub fn as_box(t: &Ty) -> Ty {
    match with_parts(t, &as_box) {
        Ty::Con(n, args) if n == HELD => Ty::Con("Box".to_string(), args),
        other => other,
    }
}

// What the name of a type is besides a name. A mark around a type says something about it that only some programs have to
// know: `Con("Box", [T])` is a T for all others. Whoever looks through marks goes by this, and a new one is entered here.
#[derive(Clone, Copy, PartialEq)]
pub enum Mark {
    None,
    Code,   // how one came by something that can be called, which otherwise is a pointer to a function
    Quiet,  // changes nothing at all, not even how it lies in memory
    Own,    // a type of its own, which can have impls that the one inside does not
    Shared, // such a type as well; inside is what an Rc, or a Weak, has
}

pub fn mark_of(name: &str, args: &Vec<Ty>) -> Mark {
    if args.is_empty() {
        return Mark::None; // nearly all are, and a mark is around something
    }
    match name {
        "Box" | "AssertUnwindSafe" | "SyncView" | "kept box" => Mark::Own,
        "Arc" | "ArcWeak" => Mark::Shared,
        "dynfn" | "fnptr" | "fnitem" | "closure" | "once" | "given" => Mark::Code,
        "Pin" | "also" | "LazyCell" | "LazyLock" => Mark::Quiet,
        _ => Mark::None,
    }
}

// What an Arc and its Weak are called where nobody can tell them from an Rc's.
pub fn unshared(name: &str) -> &str {
    match name {
        "Arc" => "Rc",
        "ArcWeak" => "Weak",
        _ => name,
    }
}

// Without its outermost mark, if it has one.
pub fn unmark(t: &Ty) -> Option<Ty> {
    let Ty::Con(n, args) = t else { return None };
    match mark_of(n, args) {
        Mark::None => None,
        Mark::Shared => Some(con1(unshared(n), args[0].clone())),
        _ => Some(args[0].clone()),
    }
}

// What all marks and tags are around, for a look. An Arc is still called that.
pub fn core(t: &Ty) -> &Ty {
    match t {
        Ty::Con(_, args) if args.is_empty() => t,
        Ty::Con(n, args) => match mark_of(n, args) {
            Mark::None | Mark::Shared => t,
            _ => core(&args[0]),
        },
        Ty::Tag(_, x) => core(x),
        _ => t,
    }
}

// A copy of what `core` and `bare` lead to: here the Arc becomes an Rc.
pub fn plainly(t: &Ty) -> Ty {
    match t {
        Ty::Con(_, args) if args.is_empty() => t.clone(),
        Ty::Con(n, args) => match mark_of(n, args) {
            Mark::Shared => con1(unshared(n), args[0].clone()),
            _ => t.clone(),
        },
        _ => t.clone(),
    }
}

// Without the marks that change nothing about how a type lies in memory.
pub fn unnamed(t: &Ty) -> Ty {
    match t {
        Ty::Con(n, args) if mark_of(n, args) == Mark::Quiet => unnamed(&args[0]),
        // The class of a `MapErr<B, fn(Box<dyn Error + Send>)>` is found by all that is said of the function.
        Ty::Fn(_, _) => t.clone(),
        _ => with_parts(t, &unnamed),
    }
}

// Of a Vec and a slice, one and one. Most of the checker takes them for the same.
pub fn other_list(a: &Ty, b: &Ty) -> bool {
    match (a, b) {
        (Ty::Tag(_, x), _) => other_list(x, b),
        (_, Ty::Tag(_, y)) => other_list(a, y),
        (Ty::Ref(x), Ty::Ref(y)) | (Ty::RefMut(x), Ty::RefMut(y)) => other_list(x, y),
        (Ty::Con(n, xs), Ty::Con(m, ys)) => n == m && (n == "Vec" && is_slice(a) != is_slice(b) || xs.iter().zip(ys).any(|(x, y)| other_list(x, y))),
        _ => false,
    }
}

// Without the mark that tells a pointer to a function from a closure, which matters only to whoever copies or drops one.
pub fn identity(t: &Ty) -> Ty {
    match t {
        Ty::Con(n, args) if n == "fnptr" => identity(&args[0]),
        _ => with_parts(t, &identity),
    }
}

// Asked for all the time: these look first, and copy only what they return.
pub fn peel(t: &Ty) -> Ty {
    match t {
        Ty::Con(n, args) => {
            if args.is_empty() {
                return t.clone();
            }
            match mark_of(n, args) {
                Mark::None => t.clone(),
                Mark::Shared => plainly(t),
                _ => if n == HELD { t.clone() } else { peel(&args[0]) },
            }
        }
        Ty::Ref(x) => ref_to(peel(x)),
        Ty::RefMut(x) => mut_to(peel(x)),
        Ty::Tag(_, x) => peel(x),
        _ => t.clone(),
    }
}

pub fn keep_own(t: &Ty) -> Ty {
    match t {
        Ty::Con(n, args) if matches!(mark_of(n, args), Mark::Code | Mark::Quiet) => keep_own(&args[0]),
        Ty::Ref(x) => ref_to(keep_own(x)),
        Ty::RefMut(x) => mut_to(keep_own(x)),
        Ty::Tag(_, x) => keep_own(x),
        _ => t.clone(),
    }
}

pub fn name_in(t: &Ty) -> &str {
    match t {
        Ty::Con(n, args) if args.is_empty() => n,
        Ty::Con(n, args) => match mark_of(n, args) {
            Mark::None => n,
            Mark::Shared => unshared(n),
            _ => name_in(&args[0]),
        },
        Ty::Param(n) => n,
        Ty::Ref(t) | Ty::RefMut(t) | Ty::Tag(_, t) => name_in(t),
        Ty::Fn(_, _) => "fn",
        Ty::Var(_) | Ty::Proj(_, _, _) => "_",
    }
}

// See ImplInfo::head.
pub fn head_of(t: &Ty) -> String {
    match core(t) {
        Ty::Param(n) if n != "Self" => "*".to_string(),
        Ty::Ref(t) | Ty::RefMut(t) => head_of(t),
        Ty::Var(_) | Ty::Proj(_, _, _) => "*".to_string(),
        other => name_in(other).to_string(),
    }
}

// Is this a Self, or something of std's with one in it?
pub fn gives_self(t: &Ty) -> bool {
    match t {
        Ty::Param(n) => n == "Self",
        Ty::Con(n, args) => ["tuple", "Option", "Result", "Vec", "Box"].contains(&n.as_str()) && args.iter().any(gives_self),
        Ty::Ref(x) | Ty::RefMut(x) => gives_self(x),
        _ => false,
    }
}

// Does this mention `Self::Something`?
pub fn names_self(t: &Ty) -> bool {
    has_inside(t, &|x| matches!(x, Ty::Proj(b, _, _) if matches!(&**b, Ty::Param(n) if n == "Self")))
}

// The `impl Fn()` that a function returns is a closure, too, and nobody will find out which.
pub fn unnamed_closures(t: &Ty) -> Ty {
    match t {
        Ty::Con(n, args) if n == "closure" && args.len() == 1 => Ty::Con(n.clone(), vec![args[0].clone(), con("?")]),
        _ => with_parts(t, &unnamed_closures),
    }
}

// With something harmless for what is not known yet.
pub fn settled(t: &Ty) -> Ty {
    match t {
        Ty::Var(_) => unit(),
        _ => with_parts(t, &settled),
    }
}

pub fn con_name(t: &Ty) -> String {
    name_in(t).to_string()
}

// Where impls for `T`, `&T` and so on may be found for this type, besides its own key.
pub fn blanket_keys(t: &Ty) -> Vec<String> {
    let mut out = match t {
        Ty::Tag(_, t) => return blanket_keys(t),
        Ty::Ref(x) => blanket_keys(x).into_iter().map(|k| format!("&{}", k)).collect(),
        Ty::RefMut(x) => blanket_keys(x).into_iter().map(|k| format!("&mut {}", k)).collect(),
        _ => Vec::new(),
    };
    out.push("*".to_string());
    out
}

pub fn keys_of(t: &Ty) -> Vec<String> {
    let mut out = vec![key_of(t)];
    out.extend(blanket_keys(t));
    out
}

// The key methods are filed under. `impl Add for &V` and `impl Add for V` are different places.
pub fn key_of(t: &Ty) -> String {
    match t {
        Ty::Tag(_, t) => key_of(t),
        Ty::Ref(t) => format!("&{}", key_of(t)),
        Ty::RefMut(t) => format!("&mut {}", key_of(t)),
        Ty::Param(n) if n != "Self" => "*".to_string(),
        Ty::Con(n, _) if is_own(t) => if n == HELD { "Box".to_string() } else { n.clone() },
        other => con_name(other),
    }
}

// Box and Arc: marks that make a type of its own, which can have impls that what is in it, or an
// Rc, does not. Everything else about them is what is underneath.
pub fn is_own(t: &Ty) -> bool {
    matches!(t, Ty::Con(n, args) if !args.is_empty() && matches!(mark_of(n, args), Mark::Own | Mark::Shared))
}

// A trait object itself, not a Box of one or a reference to one: those can have impls of their own.
pub fn is_dyn(t: &Ty) -> bool {
    match t {
        Ty::Con(n, _) => n.starts_with("dyn "),
        Ty::Tag(_, x) => is_dyn(x),
        _ => false,
    }
}

pub fn is_arc(t: &Ty) -> bool {
    matches!(t, Ty::Con(n, args) if mark_of(n, args) == Mark::Shared)
}

// What is in a Box; the Rc that an Arc amounts to.
pub fn peel_one(t: &Ty) -> Ty {
    unmark(t).unwrap_or(t.clone())
}

// Where std.rsi says Rc, for an Arc.
pub fn arced(t: &Ty) -> Ty {
    match with_parts(t, &arced) {
        Ty::Con(n, args) if n == "Rc" => Ty::Con("Arc".to_string(), args),
        Ty::Con(n, args) if n == "Weak" => Ty::Con("ArcWeak".to_string(), args),
        other => other,
    }
}

// Is this exactly that, marks included?
pub fn is_mark(t: &Ty, name: &str) -> bool {
    match t {
        Ty::Con(n, _) => n == name,
        _ => false,
    }
}

pub fn is_con(t: &Ty, name: &str) -> bool {
    match core(t) {
        Ty::Con(n, args) => if args.is_empty() { n == name } else { unshared(n) == name },
        _ => false,
    }
}

// `a..b` and its five siblings: one Ruby Range, but different types to whoever implements traits.
pub fn is_range(t: &Ty) -> bool {
    match t {
        Ty::Con(n, _) => ["Range", "RangeInclusive", "RangeFrom", "RangeTo", "RangeToInclusive", "RangeFull"].contains(&n.as_str()),
        _ => false,
    }
}

// Can `v[t]` be a slice? With std::range's new types, too.
pub fn cuts(t: &Ty) -> bool {
    is_range(t) || con_name(t).starts_with("std::range::Range") || is_bounds(t)
}

// `(Bound<usize>, Bound<usize>)`, which is a range as well.
pub fn is_bounds(t: &Ty) -> bool {
    matches!(t, Ty::Con(n, args) if n == "tuple" && args.len() == 2 && args.iter().all(|a| con_name(a) == "Bound"))
}

pub fn range_type(from: bool, to: bool, inclusive: bool) -> &'static str {
    match (from, to, inclusive) {
        (true, true, false) => "Range",
        (true, true, true) => "RangeInclusive",
        (true, false, _) => "RangeFrom",
        (false, true, false) => "RangeTo",
        (false, true, true) => "RangeToInclusive",
        (false, false, _) => "RangeFull",
    }
}

// Numbers and the like: things Ruby never changes in place.
pub fn scalar(t: &Ty) -> bool {
    let n = con_name(t);
    !is_borrow(t) && (is_int(&n) || is_float(&n) || ["bool", "char", "()"].contains(&n.as_str()))
}

pub fn is_borrow(t: &Ty) -> bool {
    match t {
        Ty::Tag(_, t) => is_borrow(t),
        Ty::Ref(_) | Ty::RefMut(_) => true,
        _ => false,
    }
}

pub fn strip(t: &Ty) -> Ty {
    match t {
        Ty::Con(n, args) if !matches!(mark_of(n, args), Mark::None | Mark::Shared) => strip(&args[0]),
        Ty::Tag(_, inner) if is_borrow(inner) => strip(inner),
        Ty::Ref(inner) | Ty::RefMut(inner) => strip(inner),
        _ => plainly(t),
    }
}

pub fn find_mut(t: &Ty) -> Option<Ty> {
    match t {
        Ty::RefMut(inner) => Some(*inner.clone()),
        Ty::Con(_, args) => args.iter().find_map(|a| find_mut(a)),
        Ty::Fn(args, ret) => args.iter().find_map(|a| find_mut(a)).or_else(|| find_mut(ret)),
        _ => None,
    }
}

// What is in a Box, however deep.
pub fn unboxed(t: &Ty) -> Option<Ty> {
    match t {
        Ty::Con(n, args) if n == "Box" || n == HELD => Some(unboxed(&args[0]).unwrap_or(args[0].clone())),
        _ => None,
    }
}

pub fn unborrowed(t: &Ty) -> &Ty {
    match t {
        Ty::Ref(x) | Ty::RefMut(x) => unborrowed(x),
        other => other,
    }
}

pub fn ref_to(t: Ty) -> Ty {
    Ty::Ref(Box::new(t))
}

pub fn mut_to(t: Ty) -> Ty {
    Ty::RefMut(Box::new(t))
}

// Every parameter as `_`, and what belongs to one (`I::Item`) as well.
pub fn blank_params(t: &Ty) -> Ty {
    match t {
        // One type here, though these say which it was.
        Ty::Con(n, args) if (n == "LazyCell" || n == "LazyLock") && !args.is_empty() => blank_params(&args[0]),
        Ty::Param(_) => con("_"),
        Ty::Proj(of, _, _) if has_inside(of, &|x| matches!(x, Ty::Param(_))) => con("_"),
        _ => with_parts(t, &blank_params),
    }
}

// Is there anything in here, the type itself included, that is `wanted`?
pub fn has_inside(t: &Ty, wanted: &dyn Fn(&Ty) -> bool) -> bool {
    wanted(t) || match t {
        Ty::Con(_, args) => args.iter().any(|a| has_inside(a, wanted)),
        Ty::Ref(x) | Ty::RefMut(x) | Ty::Tag(_, x) => has_inside(x, wanted),
        Ty::Fn(args, r) => args.iter().any(|a| has_inside(a, wanted)) || has_inside(r, wanted),
        Ty::Proj(x, _, of) => has_inside(x, wanted) || of.as_ref().is_some_and(|t| has_inside(t, wanted)),
        Ty::Param(_) | Ty::Var(_) => false,
    }
}

// The same type, with something done to each of its parts.
pub fn with_parts(t: &Ty, change: &dyn Fn(&Ty) -> Ty) -> Ty {
    match t {
        Ty::Con(_, args) if args.is_empty() => t.clone(),
        Ty::Con(n, args) => Ty::Con(n.clone(), args.iter().map(|a| change(a)).collect()),
        Ty::Ref(x) => ref_to(change(x)),
        Ty::RefMut(x) => mut_to(change(x)),
        Ty::Tag(n, x) => Ty::Tag(n.clone(), Box::new(change(x))),
        Ty::Fn(args, r) => Ty::Fn(args.iter().map(|a| change(a)).collect(), Box::new(change(r))),
        Ty::Proj(x, n, of) => Ty::Proj(Box::new(change(x)), n.clone(), of.as_ref().map(|t| Box::new(change(t)))),
        Ty::Param(_) | Ty::Var(_) => t.clone(),
    }
}

// Does it still mention a type parameter?
pub fn has_open(t: &Ty) -> bool {
    has_inside(t, &|x| match x {
        Ty::Param(_) | Ty::Proj(_, _, _) => true,
        Ty::Con(n, _) => n.starts_with("#?"),
        _ => false,
    })
}

pub fn mentions_gat(t: &Ty) -> bool {
    has_inside(t, &|x| is_mark(x, "gat~"))
}

pub fn has_proj(t: &Ty) -> bool {
    has_inside(t, &|x| matches!(x, Ty::Proj(_, _, _)))
}

// A `&&mut i32` or a `Box<&mut i32>` is the same cell as the `&mut i32`.
pub fn behind_refs(t: &Ty) -> &Ty {
    match t {
        Ty::Ref(x) => behind_refs(x),
        Ty::Con(n, args) if n == "Box" && !args.is_empty() => behind_refs(&args[0]),
        _ => t,
    }
}

pub fn has_tag(t: &Ty) -> bool {
    has_inside(t, &|x| matches!(x, Ty::Tag(_, _)))
}

pub fn has_param(t: &Ty) -> bool {
    has_inside(t, &|x| matches!(x, Ty::Param(n) if n != "!"))
}

pub fn has_blank(t: &Ty) -> bool {
    has_inside(t, &|x| is_mark(x, "_"))
}

pub fn has_var(t: &Ty) -> bool {
    has_inside(t, &|x| matches!(x, Ty::Var(_) | Ty::Proj(_, _, _) | Ty::Param(_)))
}

pub fn array_ty(elem: Ty, n: usize, is_vec: bool) -> Ty {
    if is_vec {
        return con1("Vec", elem);
    }
    Ty::Con("Array".to_string(), vec![elem, con(&format!("#{}", n))])
}

pub fn subst(t: &Ty, map: &HashMap<String, Ty>) -> Ty {
    match t {
        Ty::Param(n) => map.get(n).unwrap_or(t).clone(),
        _ => with_parts(t, &|x| subst(x, map)),
    }
}

pub fn subst_con(t: &Ty, map: &HashMap<String, Ty>) -> Ty {
    match t {
        Ty::Con(n, _) if map.contains_key(n) => map[n].clone(),
        _ => with_parts(t, &|x| subst_con(x, map)),
    }
}

// A type, written the way its author would.
pub fn show(t: &Ty) -> String {
    match t {
        Ty::Con(n, args) if args.is_empty() => if n == "tuple" { "()".to_string() } else { n.strip_prefix('#').unwrap_or(n).to_string() },
        Ty::Con(n, args) => {
            let parts: Vec<String> = args.iter().map(|a| show(a)).collect();
            if n == "tuple" {
                return format!("({})", parts.join(", "));
            }
            if n == "*ptr" {
                return format!("*mut {}", parts[0]);
            }
            if is_slice(t) {
                return format!("[{}]", parts[0]);
            }
            if n == "dynfn" {
                return format!("dyn {}", parts[0]);
            }
            if n.starts_with('#') {
                return n[1..].to_string();
            }
            format!("{}<{}>", n, parts.join(", "))
        }
        Ty::Ref(t) => format!("&{}", show(t)),
        Ty::RefMut(t) => format!("&mut {}", show(t)),
        Ty::Fn(args, r) => {
            let parts: Vec<String> = args.iter().map(|a| show(a)).collect();
            format!("fn({}) -> {}", parts.join(", "), show(r))
        }
        Ty::Param(n) => n.clone(),
        Ty::Var(_) => "_".to_string(),
        Ty::Proj(b, n, _) => format!("<{}>::{}", show(b), n),
        Ty::Tag(_, x) => show(x),
    }
}

// The type arguments: of a Vec what is in it.
pub fn payload(t: &Ty) -> Vec<Ty> {
    match peel(t) {
        Ty::Con(_, args) => args,
        _ => Vec::new(),
    }
}

pub fn is_nonzero(t: &Ty) -> bool {
    is_con(t, "std::NonZero")
}

// Is this a `&mut T`, perhaps behind further references?
pub fn holds_mut(t: &Ty) -> bool {
    match t {
        Ty::RefMut(_) => true,
        Ty::Ref(x) => holds_mut(x),
        _ => false,
    }
}

pub fn has_mut(t: &Ty) -> bool {
    match t {
        Ty::RefMut(_) => true,
        Ty::Ref(x) => has_mut(x),
        Ty::Con(_, args) => args.iter().any(has_mut),
        _ => false,
    }
}

pub fn strip_ref(t: &Ty) -> Ty {
    match t {
        Ty::Ref(x) | Ty::RefMut(x) => *x.clone(),
        other => other.clone(),
    }
}

pub fn has_slice(t: &Ty) -> bool {
    match t {
        Ty::Ref(x) => is_slice(x) || has_slice(x),
        Ty::Con(_, args) => args.iter().any(has_slice),
        _ => false,
    }
}

pub fn has_str(t: &Ty) -> bool {
    match t {
        Ty::Ref(x) => is_mark(x, "str") || has_str(x),
        Ty::Con(_, args) => args.iter().any(has_str),
        _ => false,
    }
}

// How many references are around something.
pub fn layers(t: &Ty) -> usize {
    match t {
        Ty::Ref(x) | Ty::RefMut(x) => 1 + layers(x),
        _ => 0,
    }
}

pub fn untag(t: &Ty) -> Ty {
    match t {
        Ty::Tag(_, x) => untag(x),
        _ => with_parts(t, &untag),
    }
}

// Does somebody who knows a `t` know what this parameter is? Not if it is only in a `<T as Kind>::Id`.
pub fn tells(t: &Ty, param: &str) -> bool {
    match t {
        Ty::Param(n) | Ty::Con(n, _) if n == param => true,
        Ty::Proj(_, _, _) => false,
        Ty::Con(_, args) => args.iter().any(|a| tells(a, param)),
        Ty::Ref(x) | Ty::RefMut(x) | Ty::Tag(_, x) => tells(x, param),
        Ty::Fn(args, r) => args.iter().any(|a| tells(a, param)) || tells(r, param),
        _ => false,
    }
}

// Is there a type of this name somewhere in `t`?
pub fn within(t: &Ty, name: &str) -> bool {
    has_inside(t, &|x| matches!(x, Ty::Con(n, _) | Ty::Param(n) if n == name))
}

// How the checker found out that something is a function does not make it another type. But a `dyn Fn` is one.
pub fn unlabelled(t: &Ty, closures: bool) -> Ty {
    match t {
        Ty::Con(n, args) if !closures && n == "Iter" && args.len() > 2 => con1("Iter", unlabelled(&args[0], closures)),
        // But two closures are two types, where they have a size and an address.
        Ty::Con(n, args) if closures && n == "closure" && args.len() == 2 && !is_con(&args[1], "?") => Ty::Con(n.clone(), vec![unlabelled(&args[0], closures), args[1].clone()]),
        Ty::Con(n, args) if mark_of(n, args) == Mark::Code && n != "dynfn" => unlabelled(&args[0], closures),
        // `fn(Box<dyn Fn()>)` and `fn(Box<fn()>)` are two types, and nobody loses sight of what is in there.
        Ty::Fn(_, _) => t.clone(),
        _ => with_parts(t, &|x| unlabelled(x, closures)),
    }
}

// What an impl is for, whatever its parameters are called.
pub fn alike(t: &Ty, args: &[Ty]) -> String {
    std::iter::once(t).chain(args).map(|t| format!("{:?}", blank_params(t))).collect()
}

pub fn two_of_one(name: &str) -> String {
    format!("cannot tell which `{}` this is: two impls are for types that Verneuil does not keep apart, like `*const T` and `*mut T`, or `dyn Error` and `dyn Error + Send`", name)
}
