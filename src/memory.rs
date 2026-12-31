// Pointers, for programs that look at memory (`cx.low`): which Ruby describes a type's layout,
// and which Ruby points at a place. runtime/memory.rb is the other half.
use crate::ast::*;
use crate::codegen::{Gen, Kind, get_and_set};
use crate::facts::EMPTY_ERRORS;
use crate::infer::*;
use crate::layout::Layout;
use crate::names::*;
use crate::typename::{full_name, is_vague, unclear, unknown, with_paths};

fn pointee(t: &Ty) -> Option<Ty> {
    match t {
        Ty::Con(n, args) if n == "*ptr" => Some(args[0].clone()),
        Ty::Ref(x) | Ty::RefMut(x) => Some(*x.clone()),
        _ => None,
    }
}

// The name of the finding that somebody has to do with the memory of a `t`.
fn spot(t: &Ty) -> String {
    format!("spot {}", show(&peel(t)))
}

// What becomes of a Box.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Seen {
    Pointed,
    Lent,
    Moved,
}

impl Gen {
    pub fn exact_ty(&self, e: &Expr) -> Ty {
        unnamed(&self.cx.exact(&self.cx.types[e.id]))
    }

    // Do references to this type have to be cells, because somebody compares or prints addresses?
    pub fn is_placed(&self, t: &Ty) -> bool {
        // (A `&Box<dyn Tr>` is the object in the Box, even if a `&mut` to one is a cell: see `replaceable`.)
        self.cx.low && self.kind(t) == Kind::Value && self.found.is_known(&show(&peel(t))) && !(is_boxed_dyn(t) && is_any(&peel(t)))
    }

    // Says so. The compiler starts over with this known.
    pub fn place_type(&mut self, t: &Ty) {
        self.found.want(show(&peel(t)));
    }

    // A reference of type `from` becomes a pointer. `&mut` to a number is a cell in any case.
    fn point_at(&mut self, from: &Ty, to: &Ty) {
        if matches!(from, Ty::Ref(_)) || self.kind(to) == Kind::InPlace {
            self.place_type(to);
        } else {
            self.found.want(spot(to));
        }
    }

    // Does `&mut e`, with a number or the like in there, have to know where in memory that is? Only if somebody has
    // to do with the memory of such things at all; else it is the cell that it would be in any other program.
    pub fn needs_spot(&self, e: &Expr, t: &Ty) -> bool {
        let exact = self.exact_ty(e);
        if is_box(&exact) || is_held(&exact) || self.is_placed(t) || self.found.is_known(&spot(t)) {
            return true;
        }
        match &e.kind {
            ExprKind::Path(p) => self.is_static(p),
            ExprKind::Field(_, _) => {
                let from = self.cx.chains.get(&e.id).map(|c| self.cx.exact(&c[c.len() - 1]));
                from.is_none_or(|from| is_box(&from) || self.cx.is_open(&from) || self.cx.structs.get(&con_name(&from)).is_some_and(|s| s.is_union))
            }
            ExprKind::Unary(op, inner) => op == "*" && !matches!(self.exact_ty(inner), Ty::Ref(_) | Ty::RefMut(_)),
            _ => false,
        }
    }

    // A struct is its own reference, but `&s.field` has to know what it is a field of.
    pub fn is_linked(&self, t: &Ty) -> bool {
        self.cx.low && self.kind(t) == Kind::InPlace && self.found.is_known(&show(&peel(t)))
    }

    // Does somebody ask where something is that is in such a thing?
    pub fn holds_placed(&self, t: &Ty, depth: usize) -> bool {
        let n = con_name(t);
        // (Of what is Copy, one object may be in several places.)
        depth < 4 && self.cx.low && self.cx.is_user(&n) && !self.cx.is_copy(t) && self.cx.field_types(t).iter().any(|x| self.found.is_known(&show(&peel(x))) || self.holds_placed(x, depth + 1))
    }

    // `&e`, where e is part of something and its address matters.
    pub fn linked(&mut self, e: &Expr) -> Option<String> {
        let part = matches!(&e.kind, ExprKind::Field(_, _)) || matches!(&e.kind, ExprKind::Index(_, i) if !cuts(&self.ty(i)));
        if part && self.cx.calls.get(&e.id).is_none() && self.is_linked(&self.exact_ty(e)) {
            return Some(format!("{}.linked", self.place(e, true)));
        }
        None
    }

    // `&*p` for a pointer p, in a program that asks where things are.
    pub fn linked_behind(&mut self, e: &Expr, is_mut: bool) -> Option<String> {
        let behind = matches!(&e.kind, ExprKind::Unary(op, p) if op == "*" && self.found.is_known("where") && is_con(&self.exact_ty(p), "*ptr"));
        let t = self.exact_ty(e);
        if !behind || is_slice(&t) || is_dyn(&t) || con_name(&t) == "str" || !self.is_linked(&t) {
            return None;
        }
        Some(format!("{}.linked_{}", self.place(e, is_mut), if is_mut { "live" } else { "here" }))
    }

    // `s.cell.as_ptr()`: somebody asks where such a thing is, and that must be a place in `s`.
    pub fn part_with_place(&mut self, e: &Expr, sig: &Sig, t: &Ty) -> Option<String> {
        let inside = self.cx.low && !sig.user && (sig.name == "as_ptr" && self.cx.is_cell(&sig.owner) || sig.name == "get" && sig.owner == "UnsafeCell");
        let of = payload(t).first().filter(|_| inside).map(|x| format!("where {}", show(x)))?;
        if !self.found.is_known(&of) {
            return None;
        }
        self.place_type(t);
        let mut whole = e;
        while let ExprKind::Field(base, _) | ExprKind::Index(base, _) = &whole.kind {
            whole = base;
            let of = strip(&self.exact_ty(whole)); // which may be only a reference to something that is a part itself
            self.place_type(&unbox(&of));
        }
        self.linked(e)
    }

    // A list whose items are about to be handed out as references. (No list has a str or a slice for
    // an item: then the references are the items.)
    pub fn linked_items(&mut self, list: String, item: Option<Ty>) -> String {
        match item {
            Some(Ty::Ref(t) | Ty::RefMut(t)) if self.is_linked(&t) && !is_slice(&t) && con_name(&t) != "str" => format!("Rust.linked({}, {})", list, self.type_ref(&t)),
            _ => list,
        }
    }

    // ---- layouts ----

    // The Ruby constant describing how `t` lies in memory. Defines it if this is the first use.
    pub fn type_ref(&mut self, t: &Ty) -> String {
        self.type_const(t, false)
    }

    // `later`: something being defined points at this, so it cannot come first.
    fn type_const(&mut self, t: &Ty, later: bool) -> String {
        self.for_all(|g| g.type_const_of(t, later))
    }

    fn type_const_of(&mut self, t: &Ty, later: bool) -> String {
        let mut plain = as_laid(&unwrapped(&identity(&unnamed(t))));
        if let (true, Ty::Con(n, args)) = (is_fine(), &plain) {
            if n == "MaybeUninit" {
                let named = con(&self.name_or_not(&payload(t)[0])); // `{:?}` prints that, and in memory not all of it is left
                plain = Ty::Con(n.clone(), vec![args[0].clone(), named]);
            }
        }
        for x in [t, &plain] {
            if self.kind(x) == Kind::Value {
                self.found.want(spot(x));
            }
        }
        let t = &plain;
        let shown = show(t);
        if let Some(name) = self.type_names.get(&shown).cloned() {
            let waiting = if later { None } else { self.type_queue.iter().position(|x| show(x) == shown) };
            if let Some(i) = waiting {
                // Something pointed at it before; now something has it inside.
                self.type_queue[i] = unit();
                self.define_type(t);
            }
            return format!("Rust::T::{}", name);
        }
        let simple = match shown.as_str() {
            "()" => "Unit".to_string(),
            "bool" | "char" | "str" | "f32" | "f64" => capital(&shown),
            "std::OsStr" => "Str".to_string(), // on a Unix, bytes as well
            _ => if is_int(&shown) { capital(&shown) } else { String::new() },
        };
        if !simple.is_empty() {
            return format!("Rust::T::{}", simple);
        }
        let words = shown.replace('!', "Never").replace("*mut", "Ptr").replace("&mut", "Mut").replace('&', "Ref ").replace('[', "Slice ").replace("()", "Unit");
        let mut name = capital(&words.replace("crate::", ""));
        let builtin = ["U8", "I8", "U16", "I16", "U32", "I32", "U64", "I64", "Usize", "Isize", "F32", "F64", "U128", "I128", "Bool", "Char", "Unit", "Str"];
        let base = name.clone();
        let mut n = 2;
        while builtin.contains(&name.as_str()) || self.type_names.values().any(|x| *x == name) {
            name = format!("{}{}", base, n);
            n += 1;
        }
        self.type_names.insert(shown.clone(), name.clone());
        if later {
            self.type_queue.push(t.clone());
        } else {
            self.define_type(t);
        }
        format!("Rust::T::{}", name)
    }

    // What rustc calls it, or a question mark.
    pub fn name_or_not(&self, t: &Ty) -> String {
        let t = with_paths(t, &self.cx);
        let homes = &self.cx.homes;
        if is_vague(&t, homes) || unclear(&t, true).or(unknown(&t, homes)).is_some() { "?".to_string() } else { full_name(&t, homes) }
    }

    fn define_type(&mut self, t: &Ty) {
        let t = &identity(t);
        let shown = show(t);
        let outermost = self.type_queue.is_empty();
        let mark = self.type_queue.len();
        self.type_queue.push(unit());
        let text = self.describe(t, &shown);
        self.type_defs.push(format!("{} = {}", self.type_names[&shown], text));
        self.type_queue.remove(mark);
        while outermost && !self.type_queue.is_empty() {
            let next = self.type_queue.remove(0);
            if !is_unit(&next) {
                self.define_type(&next);
            }
        }
    }

    fn describe(&mut self, t: &Ty, shown: &str) -> String {
        let layout = self.cx.layout_of(t).ok();
        let (size, align) = match &layout {
            Some(l) => (l.size.to_string(), l.align),
            None => ("nil".to_string(), 8),
        };
        let cell = if self.kind(t) == Kind::Value { ", cell: true" } else { "" };
        let wide = if size == "16" { ", 16" } else { "" };
        if let (", 16", Some(x)) = (wide, match t { Ty::Ref(x) | Ty::RefMut(x) => Some(&**x), Ty::Con(_, args) => args.first(), _ => None }) {
            if is_dyn(&peel(x)) {
                self.found.want("dyn".to_string()); // the other half says which type is behind it
            }
        }
        match t {
            Ty::Ref(x) | Ty::RefMut(x) => {
                let by_cell = self.kind(&replaceable(peel(x), || is_boxed_dyn(x) && matches!(t, Ty::RefMut(_)))) == Kind::Value;
                if let Ty::Ref(_) = t {
                    self.place_type(x);
                }
                let to = self.type_const(x, true);
                return format!("ref(\"{}\"{}{}) {{ {} }}", shown, wide, if by_cell { ", cell: true" } else { "" }, to);
            }
            // What `dlsym` found can only be called by somebody who knows what C function it is.
            Ty::Fn(args, ret) if !self.foreign.is_empty() => {
                let kinds: Vec<Option<String>> = args.iter().map(|a| c_kind(a)).collect();
                let back = if is_unit(ret) { Some("void".to_string()) } else { c_kind(ret) };
                return match back {
                    Some(r) if kinds.iter().all(|k| k.is_some()) => {
                        let kinds: Vec<String> = kinds.into_iter().flatten().map(|k| format!(":{}", k)).collect();
                        format!("code(\"{}\", [{}], :{})", shown, kinds.join(", "), r)
                    }
                    _ => format!("code(\"{}\")", shown),
                };
            }
            Ty::Fn(_, _) => return format!("code(\"{}\")", shown),
            _ => {}
        }
        let (n, args) = match t {
            // A number in a struct of its own: any bytes will do, if they are not all zero.
            Ty::Con(n, args) if ["std::NonZero", "std::Wrapping", "std::Saturating"].contains(&n.as_str()) => {
                let class = self.class_ref(t);
                return format!("struct(\"{}\", {}, {}, {}, [0, {}, :_0])", shown, size, align, class, self.type_ref(&args[0]));
            }
            Ty::Con(n, _) if n == "std::Duration" => {
                let class = self.class_ref(t);
                return format!("duration(\"{}\", {}, {}, {})", shown, size, align, class);
            }
            Ty::Con(n, _) if EMPTY_ERRORS.contains(&n.as_str()) => {
                return format!("struct(\"{}\", 0, 1, Rust::{})", shown, n);
            }
            Ty::Con(n, _) if n.starts_with("std::") && !n.starts_with("std::arch::") => return format!("opaque(\"{}\", {}, {}{})", shown, size, align, cell),
            Ty::Con(n, args) => (n.clone(), args.clone()),
            _ => return format!("opaque(\"{}\", {}, {}{})", shown, size, align, cell),
        };
        if n == "fnitem" {
            return format!("opaque(\"{}\", 0, 1{}){}", shown, cell, self.only_fn(&args));
        }
        let own = self.cx.is_user(&n);
        if n.starts_with("Atomic") && !own {
            let inner = if n == "AtomicPtr" { con1("*ptr", args[0].clone()) } else { con(&n[6..].to_lowercase()) };
            let inner = self.type_ref(&inner);
            return format!("wrap(\"{}\", {}, Rust::Atomic)", shown, inner);
        }
        if n.starts_with("dyn ") || n == "dynfn" {
            return format!("dyn(\"{}\")", shown);
        }
        match n.as_str() {
            _ if own => {}
            "*ptr" | "NonNull" => return format!("ptr(\"{}\"{}) {{ {} }}", shown, wide, self.type_const(&args[0], true)),
            "Box" => {
                let by_cell = self.kind(&replaceable(peel(&args[0]), || is_boxed_dyn(&args[0]))) == Kind::Value;
                return format!("box(\"{}\"{}{}) {{ {} }}", shown, wide, if by_cell { ", cell: true" } else { "" }, self.type_const(&args[0], true));
            }
            "kept box" => return format!("held(\"{}\") {{ {} }}", shown, self.type_const(&args[0], true)),
            "Rc" | "Weak" | "Arc" | "ArcWeak" => return format!("{}(\"{}\"{}) {{ {} }}", if n.ends_with("Weak") { "weak" } else { "rc" }, shown, wide, self.type_const(&args[0], true)),
            "Vec" if is_slice(t) => return format!("slice(\"{}\", {})", shown, self.type_ref(&args[0])),
            "Array" => return format!("array(\"{}\", {}, {})", shown, self.type_ref(&args[0]), &con_name(&args[1])[1..]),
            "Cell" | "UnsafeCell" | "ManuallyDrop" => {
                return format!("wrap(\"{}\", {}, Rust::{})", shown, self.type_ref(&args[0]), n);
            }
            "MaybeUninit" => {
                let name = args.get(1).map(con_name).unwrap_or_else(|| self.name_or_not(&args[0]));
                return format!("raw({:?}, {}, {}, Rust::MaybeUninit)", format!("MaybeUninit<{}>", name), size, align);
            }
            "PhantomData" => return format!("struct(\"{}\", 0, 1, Rust::PhantomData)", shown),
            "Cow" => return format!("opaque(\"{}\", {}, {}{})", shown, size, align, cell),
            "Ordering" => {
                return format!("enum(\"{}\", 1, 1, [0, 1], [255, Rust::Ordering::Less], [0, Rust::Ordering::Equal], [1, Rust::Ordering::Greater])", shown);
            }
            _ => {}
        }
        if self.cx.is_open(t) {
            let s = self.cx.structs[&n].clone();
            let l = self.cx.flexible(t);
            let Some(l) = l else { return format!("opaque(\"{}\", nil, 8{})", shown, cell) };
            let types = self.cx.fields_of(&s.generics, &args, &s.fields);
            let pack = s.repr.iter().find_map(|r| r.strip_prefix("packed")).map(|r| r.trim_matches(['(', ')']).parse().unwrap_or(1));
            return format!("open(\"{}\", {}, {}, {}{})", shown, l.align, pack.map_or("nil".to_string(), |p: usize| p.to_string()), self.class_ref(t), self.pieces(&l, &types, &s.fields));
        }
        let layout = match layout {
            Some(l) => l,
            None => {
                return match self.only_field(t, &n, &args) {
                    Some(fields) => format!("struct(\"{}\", nil, {}, {}{})", shown, self.cx.flexible(t).map(|l| l.align).unwrap_or(8), self.class_ref(t), fields),
                    None => format!("opaque(\"{}\", nil, 8{})", shown, cell),
                };
            }
        };
        if n == "tuple" || n == "Range" {
            let args = if n == "Range" { vec![args[0].clone(), args[0].clone()] } else { args };
            let mut items = Vec::new();
            for (at, x) in layout.offsets.iter().zip(&args) {
                items.push(format!(", [{}, {}]", at, self.type_ref(x)));
            }
            return format!("{}(\"{}\", {}, {}{})", n.to_lowercase(), shown, size, align, items.join(""));
        }
        if let Some(s) = self.cx.structs.get(&n).cloned() {
            if s.is_union {
                let types = self.cx.fields_of(&s.generics, &args, &s.fields);
                let mut fields = Vec::new();
                for (f, t) in s.fields.iter().zip(&types) {
                    fields.push(format!(", {}: {}", ident(&f.name), self.type_ref(t)));
                }
                return format!("raw(\"{}\", {}, {}, {}{})", shown, size, align, self.class_ref(t), fields.join(""));
            }
            if self.cx.is_user(&n) || n == "Reverse" {
                let types = self.cx.fields_of(&s.generics, &args, &s.fields);
                let class = if self.cx.is_user(&n) { self.class_ref(t) } else { format!("Rust::{}", n) };
                return format!("struct(\"{}\", {}, {}, {}{})", shown, size, align, class, self.pieces(&layout, &types, &s.fields));
            }
        } else if let Some(e) = self.cx.enums.get(&n).cloned() {
            let tag = match layout.tag {
                Some((at, size)) => format!("[{}, {}]", at, size),
                None => "nil".to_string(),
            };
            let mut variants = Vec::new();
            for (i, v) in e.variants.iter().enumerate() {
                if layout.tags[i].is_none() && layout.variants[i].never && !layout.never {
                    continue; // whatever has no number of its own is the variant that there can be
                }
                let types = self.cx.fields_of(&e.generics, &args, &v.fields);
                let number = match &layout.tags[i] {
                    Some(k) => k.to_string(),
                    None => "nil".to_string(),
                };
                let class = self.ctor_name(t, &v.name, true);
                variants.push(format!(", [{}, {}{}]", number, class, self.pieces(&layout.variants[i], &types, &v.fields)));
            }
            return format!("enum(\"{}\", {}, {}, {}{})", shown, size, align, tag, variants.join(""));
        }
        format!("opaque(\"{}\", {}, {}{})", shown, size, align, cell)
    }

    // The function that has this type, all of which is known without looking at any bytes.
    fn only_fn(&mut self, args: &Vec<Ty>) -> String {
        if let Some(Ty::Con(id, of)) = args.get(1) {
            let Ok(sig) = id[1..].parse() else { return String::new() }; // `Some`
            let c = Callee { sig, args: of[1..].to_vec(), self_ty: of[0].clone() };
            let sig = &self.cx.sigs[c.sig];
            if sig.owner.is_empty() && sig.user && !self.is_tracked(c.sig) && !self.cx.mixed_fns.contains(id) {
                let c = self.cx.close(&c);
                return format!(" {{ TOPLEVEL_BINDING.receiver.method(:{}) }}", self.name_ref(&c));
            }
        }
        String::new()
    }

    // A struct whose size nobody knows, but that is nothing but a wrapper: where its fields are.
    fn only_field(&mut self, t: &Ty, n: &str, args: &Vec<Ty>) -> Option<String> {
        let s = self.cx.structs.get(n).cloned()?;
        if s.is_union || !self.cx.is_user(n) || self.kind(t) == Kind::Value {
            return None;
        }
        let types = self.cx.fields_of(&s.generics, args, &s.fields);
        if let Some(l) = self.cx.flexible(t) {
            return Some(self.pieces(&l, &types, &s.fields));
        }
        let big = types.iter().filter(|t| !matches!(self.cx.layout_of(t), Ok(l) if l.size == 0)).count();
        if big != 1 {
            return None;
        }
        Some(types.iter().zip(&s.fields).map(|(t, f)| format!(", [0, {}, :{}]", self.type_ref(t), ident(&f.name))).collect())
    }

    fn pieces(&mut self, layout: &Layout, types: &[Ty], fields: &[FieldDef]) -> String {
        let mut out = String::new();
        for (i, t) in types.iter().enumerate() {
            out.push_str(&format!(", [{}, {}, :{}]", layout.offsets[i], self.type_ref(t), ident(&fields[i].name)));
        }
        out
    }

    // ---- places ----

    // Of what takes no room, only a variable is somewhere: a Box or a constant of it is nowhere.
    pub fn with_a_place(&self, e: &Expr, s: String) -> String {
        let ExprKind::Path(p) = &e.kind else { return s };
        let variable = !p.is_self() && (self.variable(p).is_some() || self.is_static(p));
        if variable && self.holds_nothing(&self.exact_ty(e)) { format!("Rust::Mem.named({})", s) } else { s }
    }

    // A Ptr to a place: `&raw mut e`.
    pub fn place(&mut self, e: &Expr, is_mut: bool) -> String {
        if matches!(&e.kind, ExprKind::Index(_, _)) { self.sited(e, &|g| g.place_of(e, is_mut)) } else { self.place_of(e, is_mut) }
    }

    fn place_of(&mut self, e: &Expr, is_mut: bool) -> String {
        if is_mut {
            self.mark_written(e);
        }
        let e = self.inner_place(e);
        let t = self.exact_ty(e);
        let ty = self.type_ref(&t);
        // A Box is a pointer of its own, even where the thing in it stands for both.
        let boxed = is_box(&t);
        let by_cell = boxed || self.kind(&t) == Kind::Value;
        match &e.kind {
            ExprKind::Path(p) => {
                let n = self.expr(e);
                if let Some(place) = n.strip_suffix(".v").filter(|n| n.starts_with("Rust.ffi_static(")) {
                    return place.to_string();
                }
                let given = p.is_self() && self.cx.sigs[self.def_sig].self_kind == SelfKind::Value;
                if by_cell && given && n == "me" {
                    return self.local_place(&n, "at", &ty);
                }
                if n == "me" || n == "self" || !by_cell {
                    let n = self.with_a_place(e, n);
                    return format!("Rust::Ptr.of({}, {})", n, ty);
                }
                if p.segs.len() == 1 && (self.variable(p).is_some() || n == "this" && p.is_self()) {
                    return self.local_place(&n, "at", &ty);
                }
                if n.starts_with('$') {
                    return format!("Rust::Ptr.global(:{}, {}, {})", n, ty, get_and_set(&n));
                }
                if self.is_static(p) {
                    return format!("Rust::Ptr.global(:{}, {}, -> {{ {} }}, nil)", n, ty, n);
                }
                format!("Rust::Ptr.temp({}, {})", ty, n)
            }
            ExprKind::Field(base, name) => {
                let owner = self.owner_place(base, e.id, is_mut);
                let from = match self.cx.chains.get(&e.id) {
                    Some(c) => self.cx.exact(&c[c.len() - 1]),
                    None => return format!("Rust::Ptr.of({}, {})", self.expr(e), ty),
                };
                let key = field_key(name);
                match self.cx.field_place(&unbox(&from), name) {
                    // Two functions in a tuple are in the same place: neither takes any room.
                    Some((at, _)) if by_cell && self.cx.layout_of(&self.cx.exact(&t)).is_ok_and(|l| l.size == 0) => format!("{}.empty_field({}, {}, {})", owner, at, key, ty),
                    // The slice at the end of a struct knows its length from the pointer.
                    Some((at, x)) if self.cx.is_unsized(&x) => format!("{}.last_field({}, {}, {})", owner, at, key, ty),
                    Some((at, _)) => format!("{}.field({}, {})", owner, at, ty),
                    None if self.cx.is_open(&unbox(&from)) => {
                        self.found.want("dyn".to_string());
                        format!("{}.open_field({}, {})", owner, key, ty)
                    }
                    None => {
                        // The layout is unknown, but the object is there to point into.
                        let s = self.base(base, e.id);
                        if by_cell || is_dyn(&self.exact_ty(e)) { format!("Rust::Ptr.part({}, {}, {})", s, key, ty) } else { format!("Rust::Ptr.of({}, {})", self.expr(e), ty) }
                    }
                }
            }
            ExprKind::Index(base, i) if self.cx.calls.get(&e.id).is_none() => {
                let owner = con_name(&self.chain_end(e.id));
                if ["Vec", "Array"].contains(&owner.as_str()) {
                    if owner == "Array" && !cuts(&self.ty(i)) && self.cx.chains[&e.id].len() == 1 && self.is_place(base) && !is_own(&self.exact_ty(base)) {
                        let whole = self.place(base, is_mut);
                        return format!("{}.item({}, {})", whole, self.rv(i), ty);
                    }
                    let s = self.base(base, e.id);
                    if cuts(&self.ty(i)) {
                        let k = self.slice_range(i);
                        return format!("Rust::Ptr.of({}.slice_mut({}), {})", atom(&s), strip_parens(&k), ty);
                    }
                    let k = self.rv(i);
                    if owner == "Array" {
                        let from = self.cx.exact(&self.cx.chains[&e.id][self.cx.chains[&e.id].len() - 1]);
                        if self.found.is_known("where") {
                            self.place_type(&unbox(&from)); // so whoever made the reference says where the list is
                        }
                        let whole = self.type_ref(&unbox(&from));
                        return format!("Rust.element({}, {}, {}, {})", s, k, ty, whole);
                    }
                    return format!("Rust.element({}, {}, {})", s, k, ty);
                }
                if by_cell && owner != "str" && owner != "String" {
                    let s = self.base(base, e.id);
                    let k = self.rv(i);
                    return format!("Rust::Ptr.of({}.{}({}), {})", atom(&s), if owner == "VecDeque" { "pick_ref" } else { "ref_at" }, k, ty);
                }
                format!("Rust::Ptr.of({}, {})", self.expr(e), ty)
            }
            ExprKind::Index(base, i) if is_mut && by_cell => {
                format!("Rust::Ptr.of({}, {})", self.index_mut(e, base, i), ty)
            }
            ExprKind::Index(_, _) => {
                if self.cx.calls.contains_key(&e.id) && self.kind(&t) == Kind::Value {
                    self.place_type(&t); // for the program's own `index` to give more than the number
                }
                self.whole_place = self.is_placed(&t);
                let s = self.expr(e);
                self.whole_place = false;
                format!("Rust::Ptr.of({}, {})", s, ty)
            }
            ExprKind::Unary(op, inner) if op == "*" => self.target(inner, &t, &ty, is_mut),
            _ => {
                let s = self.hold(e);
                if let Some(tmp) = self.kept_in(&s).filter(|_| is_mut && by_cell) {
                    return format!("{}; Rust::Ptr.local({}, {}))", &s[..s.len() - 1], ty, get_and_set(tmp));
                }
                let how = if !is_mut && by_cell && self.is_constant(e) { "constant" } else { "temp" };
                format!("Rust::Ptr.{}({}, {})", how, ty, s)
            }
        }
    }

    // Two references to one variable have to agree, so the variable gets one Ptr, on demand.
    fn local_place(&mut self, n: &str, what: &str, ty: &str) -> String {
        let at = format!("{}_{}", n.trim_end_matches(['?', '!']), what);
        self.pin(n, &at);
        format!("({} ||= Rust::Ptr.local({}, {}))", at, ty, get_and_set(n))
    }

    // A number in a Box is in Ruby a number in whatever holds the Box, so its address does not
    // survive the Box moving. `n` is a variable, or a field with a dot. Pointed at and moved is too much.
    pub fn box_seen(&mut self, n: &str, what: Seen) {
        let key = if n.starts_with('.') { n.to_string() } else { format!("{} {}", self.fn_count, n) };
        self.boxes.entry(key).or_insert_with(Vec::new).push(what);
        self.check_boxes();
    }

    // From here on, a Box of a number is an object of its own.
    fn keep_boxes(&mut self) {
        self.found.want("boxes".to_string());
    }

    // A reference made from the Box only matters if references get turned into pointers.
    fn check_boxes(&mut self) {
        let lent = self.casts_refs;
        let both = |seen: &Vec<Seen>| seen.contains(&Seen::Moved) && (seen.contains(&Seen::Pointed) || lent && seen.contains(&Seen::Lent));
        if self.boxes.values().any(both) {
            self.keep_boxes();
        }
    }

    // mem::swap, replace and take of whole Boxes with objects in them: Ruby's would exchange what is in
    // the objects, and pointers to them could tell.
    pub fn trade_boxes(&mut self, name: &str, args: &Vec<Expr>) -> Option<String> {
        let boxed = match self.cx.exact(&self.cx.types[args[0].id]) {
            Ty::RefMut(x) if self.cx.low && is_box(&unnamed(&x)) => unbox(&unnamed(&x)),
            _ => return None,
        };
        if self.kind(&boxed) != Kind::InPlace || con_name(&boxed).starts_with("dyn ") {
            return None;
        }
        let places: Vec<&Expr> = args.iter().filter_map(|a| match &a.kind {
            ExprKind::Ref(true, x) if self.simple_place(x) => Some(&**x),
            _ => None,
        }).collect();
        if places.len() != if name == "swap" { 2 } else { 1 } {
            self.box_seen(&format!(".*{}", show(&boxed)), Seen::Moved);
            return None;
        }
        let tmp = self.temp();
        let new = if name == "swap" { self.expr(places[1]) } else if name == "replace" { self.val(&args[1]) } else { return None };
        let tracks = std::mem::replace(&mut self.tracks, false); // nothing is dropped here
        let mut steps = vec![format!("{} = {}", tmp, self.expr(places[0])), self.assign(places[0], &new)];
        steps.push(if name == "swap" { self.assign(places[1], &tmp) } else { tmp });
        self.tracks = tracks;
        Some(format!("({})", steps.join("; ")))
    }

    // Is this a Box around something Ruby has only by value?
    pub fn boxes_value(&self, e: &Expr) -> bool {
        self.cx.low && match self.exact_ty(e) {
            Ty::Con(n, args) if n == "Box" => self.kind(&args[0]) == Kind::Value && !con_name(&args[0]).starts_with("dyn "),
            _ => false,
        }
    }

    // What dereferencing `inner` leads to.
    fn target(&mut self, inner: &Expr, t: &Ty, ty: &str, is_mut: bool) -> String {
        let from = self.exact_ty(inner);
        if let Some(to) = pointee(&from) {
            let s = self.hold(inner);
            if is_con(&from, "*ptr") {
                return s;
            }
            self.point_at(&from, &to);
            self.hand_on_self(inner);
            return format!("Rust::Ptr.of({}, {})", s, ty);
        }
        if is_box(&from) {
            if self.kind(t) == Kind::InPlace {
                self.box_seen(&format!(".*{}", show(t)), if self.lending { Seen::Lent } else { Seen::Pointed });
                let s = self.hold(inner);
                return format!("Rust::Ptr.of({}, {})", s, ty);
            }
            if let ExprKind::Path(p) = &inner.kind {
                if p.segs.len() == 1 && self.variable(p).is_some() {
                    let n = self.expr(inner);
                    self.box_seen(&n, if self.lending { Seen::Lent } else { Seen::Pointed });
                    return self.local_place(&n, "box", ty);
                }
            }
            match &inner.kind {
                // Structs stay the same object wherever they go, and what is in them goes along.
                ExprKind::Field(_, name) => self.box_seen(&format!(".{}", name), if self.lending { Seen::Lent } else { Seen::Pointed }),
                _ if self.lending => {}
                _ => self.keep_boxes(),
            }
            return format!("Rust.box_ptr({}, {})", self.place(inner, is_mut), ty);
        }
        let s = self.hold(inner);
        self.behind(s, &from, t, ty, is_mut)
    }

    // The place that this leads to, which is an Rc, a guard or something else with a `deref`, but no reference.
    pub fn behind(&mut self, s: String, from: &Ty, t: &Ty, ty: &str, is_mut: bool) -> String {
        if con_name(from) == "Rc" {
            return format!("Rust.rc_ptr({}, {})", s, ty);
        }
        if is_held(from) {
            return format!("Rust::Ptr.of({}, {})", s, ty);
        }
        if is_guard(&con_name(from)) {
            return format!("Rust::Ptr.of({}, {})", if self.kind(t) == Kind::InPlace { format!("{}.v", atom(&s)) } else { s }, ty);
        }
        if con_name(from) == "ManuallyDrop" {
            let at = if self.kind(t) == Kind::InPlace { "v" } else { "ref_at(0)" };
            return format!("Rust::Ptr.of({}.{}, {})", atom(&s), at, ty);
        }
        let from = peel(from);
        if self.is_placed(t) || is_mut && self.kind(t) == Kind::Value {
            let c = if is_mut { self.cx.deref_callee(&from, "deref_mut") } else { None };
            if let Some(c) = c.or_else(|| self.cx.deref_callee(&from, "deref")) {
                return format!("Rust::Ptr.of({}.{}, {})", atom(&s), self.name_ref(&c), ty);
            }
        }
        format!("Rust::Ptr.of({}, {})", self.step(s, &from), ty)
    }

    // The place of whatever `.field` is a field of, after auto-deref.
    fn owner_place(&mut self, base: &Expr, at: usize, is_mut: bool) -> String {
        let chain = self.cx.chains[&at].clone();
        if chain.len() == 1 && self.is_place(base) && !is_box(&self.exact_ty(base)) {
            return self.place(base, is_mut);
        }
        let end = self.cx.exact(&chain[chain.len() - 1]);
        let ty = self.type_ref(&unbox(&end));
        let s = self.base(base, at);
        format!("Rust::Ptr.of({}, {})", s, ty)
    }

    // Any expression that is a reference or a pointer, as a pointer to `to`.
    pub fn pointer_to(&mut self, e: &Expr, to: &Ty) -> String {
        let from = self.exact_ty(e);
        if let ExprKind::Ref(is_mut, x) = &e.kind {
            let have = self.exact_ty(x);
            let s = match literal_bytes(e) {
                Some(bytes) => format!("Rust::Ptr.of({}, {})", bytes, self.type_ref(&have)),
                None => self.place(x, *is_mut),
            };
            return self.led(s, None, *is_mut, &have, to);
        }
        let s = literal_bytes(e).unwrap_or_else(|| self.expr(e));
        if is_con(&from, "*ptr") {
            return self.retype(s, &pointee(&from).unwrap(), to);
        }
        if let Some(x) = pointee(&from) {
            if is_slice(&x) && show(&x) == "[u8]" {
                self.found.want("str".to_string()); // these may be the bytes of some text
            }
            self.point_at(&from, &x);
            self.hand_on_self(e);
            if self.kind(&x) == Kind::Value && !self.casts_refs {
                self.casts_refs = true;
                self.check_boxes();
            }
            let ty = self.type_ref(&x);
            let shared = matches!(peel(&from), Ty::Ref(_)) && !self.is_placed(&x);
            let object = if shared || self.kind(&x) == Kind::InPlace { Some(s.clone()) } else { None };
            return self.led(format!("Rust::Ptr.of({}, {})", s, ty), object, matches!(peel(&from), Ty::RefMut(_)), &x, to);
        }
        let ty = self.type_ref(to);
        if is_mark(&from, "NonNull") {
            return format!("{}.cast({})", atom(&s), ty);
        }
        if is_int(&con_name(&from)) {
            return format!("Rust::Ptr.at({}, {})", s, ty);
        }
        if con_name(&from) == "fn" {
            return format!("Rust::Ptr.code({}, {})", s, ty);
        }
        if is_con(&from, "Array") {
            // `b"text" as *const u8`: a literal is a reference that does not look like one.
            let whole = self.type_ref(&from);
            return self.led(format!("Rust::Ptr.of({}, {})", s, whole), Some(s), false, &from, to);
        }
        die(e.line, &format!("cannot make a pointer out of `{}`", show(&from)))
    }

    // A reference to a `from` where one to a `to` is wanted: `from_ref(&boxed)` for a `&[T]` is about what is in
    // the box. `s` is a pointer to the `from`, `object` the thing itself if it is at hand.
    fn led(&mut self, s: String, object: Option<String>, is_mut: bool, from: &Ty, to: &Ty) -> String {
        let mut steps = Vec::new();
        let mut t = from.clone();
        while show(&t) != show(to) {
            let next = match &t {
                Ty::Ref(x) | Ty::RefMut(x) => Some(*x.clone()),
                Ty::Con(n, args) if n == "Box" || n == "Arc" => Some(args[0].clone()),
                Ty::Con(n, _) if n == "*ptr" => None,
                _ => self.cx.deref_step(&t),
            };
            match next {
                Some(x) => {
                    steps.push(t);
                    t = self.cx.exact(&x);
                }
                None => {
                    if let Some(inside) = self.unsized_inside(&strip(from), &strip(to)) {
                        let ty = self.type_ref(to);
                        self.found.want("dyn".to_string()); // whoever leads there has to know what it is
                        let x = object.unwrap_or(format!("{}.v", atom(&s)));
                        return format!("Rust::Ptr.of({}, {})", self.unsized_as(&x, &strip(from), &strip(to), &if is_mut { mut_to(unit()) } else { ref_to(unit()) }, &inside), ty);
                    }
                    return self.retype(s, from, to);
                }
            }
        }
        let mut s = s;
        let mut object = object;
        for i in 0..steps.len() {
            let have = steps[i].clone();
            let next = if i + 1 < steps.len() { steps[i + 1].clone() } else { to.clone() };
            let ty = self.type_ref(&next);
            let in_place = self.kind(&next) == Kind::InPlace;
            if is_box(&have) && !in_place {
                s = format!("Rust.box_ptr({}, {})", s, ty);
                object = None;
                continue;
            }
            let x = object.unwrap_or(format!("{}.v", atom(&s)));
            if is_mark(&have, "Rc") || is_mark(&have, "Arc") {
                s = format!("Rust.rc_ptr({}, {})", x, ty);
                object = None;
                continue;
            }
            let x = if is_box(&have) || pointee(&have).is_some() {
                x
            } else {
                match self.cx.deref_callee(&peel(&have), "deref_mut") {
                    Some(c) if is_mut => format!("{}.{}", atom(&x), self.name_ref(&c)),
                    _ => self.step(x, &peel(&have)),
                }
            };
            s = format!("Rust::Ptr.of({}, {})", x, ty);
            object = if in_place { Some(x) } else { None };
        }
        s
    }

    // What `{:p}` prints for this.
    pub fn address_of(&mut self, e: &Expr) -> String {
        let t = self.exact_ty(e);
        if let Some(to) = pointee(&t) {
            self.pointer_to(e, &to)
        } else if is_mark(&t, "NonNull") {
            self.hold(e)
        } else if is_box(&t) || is_held(&t) || is_mark(&t, "Rc") || is_mark(&t, "Arc") {
            let to = match &t {
                Ty::Con(_, args) => args[0].clone(),
                _ => unit(),
            };
            let ty = self.type_ref(&to);
            self.target(e, &to, &ty, false)
        } else if con_name(&t) == "fn" {
            format!("Rust::Ptr.code({}, Rust::T::Unit)", self.hold(e))
        } else {
            self.shown(e)
        }
    }

    // `struct Text(str)`, `struct Slice<T> { items: [T] }`: a struct around this slice and nothing else.
    // Gives the name of the field; None if `to` is anything else.
    pub fn wraps(&mut self, from: &Ty, to: &Ty) -> Option<String> {
        let s = self.cx.structs.get(&con_name(to)).cloned()?;
        if !(is_slice(from) || con_name(from) == "str") || s.fields.len() != 1 || !self.cx.is_user(&con_name(to)) {
            return None;
        }
        let args = match peel(to) {
            Ty::Con(_, args) => args,
            _ => Vec::new(),
        };
        let types = self.cx.fields_of(&s.generics, &args, &s.fields);
        if show(&types[0]) == show(from) { Some(ident(&s.fields[0].name)) } else { None }
    }

    // Is the last thing in this struct a slice?
    fn ends_in_slice(&self, t: &Ty) -> bool {
        is_slice(t) || con_name(t) == "str" || self.cx.structs.contains_key(&con_name(t)) && self.cx.field_types(t).last().is_some_and(|x| self.ends_in_slice(x))
    }

    // The same address, looked at as another type.
    pub fn retype(&mut self, s: String, from: &Ty, to: &Ty) -> String {
        if show(from) == show(to) {
            return s;
        }
        let ty = self.type_ref(to);
        if self.cx.is_user(&con_name(to)) && con_name(from) == con_name(to) && self.ends_in_slice(to) && !self.ends_in_slice(from) {
            // `Holder<[u8; 3]>` as a `Holder<[u8]>` is the same to Ruby.
            return format!("{}.unsize({}, {}) {{ |x| x }}", s, ty, self.type_ref(from));
        }
        if let Some(field) = self.wraps(from, to) {
            let class = self.class_ref(to);
            return format!("{}.wrapped({}, :@{}, {})", s, class, field, ty);
        }
        if let Some(field) = self.wraps(to, from) {
            return format!("{}.unwrapped(:@{}, {})", s, field, ty);
        }
        if is_slice(to) && con_name(from).ends_with("::CStr") && self.cx.in_rust(&con_name(from)) {
            return format!("{}.unwrapped(:@all, {})", s, ty);
        }
        if is_slice(to) && is_con(from, "Array") {
            if let Ty::Con(_, args) = from {
                return format!("{}.slice_of({}, {})", s, &con_name(&args[1])[1..], ty);
            }
        }
        let name = con_name(to);
        if name.starts_with("dyn ") && !con_name(from).starts_with("dyn ") {
            let have = self.type_ref(from);
            let object = self.object("x", &if is_own(from) { from.clone() } else { peel(from) }, to);
            return format!("{}.unsize({}, {}) {{ |x| {} }}", s, ty, have, object);
        }
        format!("{}.cast({})", s, ty)
    }
}

// How C passes a value of this type, if it knows it at all.
pub fn c_kind(t: &Ty) -> Option<String> {
    match unbox(t) {
        Ty::Ref(_) | Ty::RefMut(_) | Ty::Fn(_, _) => Some("ptr".to_string()),
        Ty::Con(n, _) if n == "*ptr" || n == "NonNull" => Some("ptr".to_string()),
        Ty::Con(n, _) if is_int(&n) || is_float(&n) => Some(n),
        _ => None,
    }
}

// `b"text"`: the same bytes at the same address, wherever the program says so.
pub fn literal_bytes(e: &Expr) -> Option<String> {
    let x = if let ExprKind::Ref(false, x) = &e.kind { x } else { e };
    let ExprKind::Array(items, false) = &x.kind else { return None };
    let bytes: Option<Vec<String>> = items.iter().map(|i| match &i.kind {
        ExprKind::Int(n, suffix) if suffix == "u8" => Some(n.clone()),
        _ => None,
    }).collect();
    bytes.filter(|b| !b.is_empty()).map(|b| format!("Rust.literal([{}])", b.join(", ")))
}

pub fn is_box(t: &Ty) -> bool {
    is_mark(t, "Box")
}

pub fn unbox(t: &Ty) -> Ty {
    match t {
        Ty::Con(n, args) if n == "Box" => unbox(&args[0]),
        Ty::Ref(x) | Ty::RefMut(x) => unbox(x),
        other => other.clone(),
    }
}

// `u8` to `U8`, `list node u8` to `ListNodeU8`.
fn capital(s: &str) -> String {
    let mut out = String::new();
    for word in s.split(|c: char| !c.is_alphanumeric()) {
        let mut chars = word.chars();
        if let Some(c) = chars.next() {
            out.push_str(&c.to_uppercase().to_string());
            out.push_str(chars.as_str());
        }
    }
    out
}

// In memory an AssertUnwindSafe is what is in it.
fn unwrapped(t: &Ty) -> Ty {
    match t {
        Ty::Con(n, args) if n == "AssertUnwindSafe" || n == "SyncView" => unwrapped(&args[0]),
        Ty::Con(n, args) => Ty::Con(n.clone(), args.iter().map(unwrapped).collect()),
        Ty::Ref(x) => ref_to(unwrapped(x)),
        Ty::RefMut(x) => mut_to(unwrapped(x)),
        other => other.clone(),
    }
}
