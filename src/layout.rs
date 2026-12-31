// Where rustc puts things: the size, alignment and field offsets of every type, worked out the
// way rustc_abi does it for a 64-bit machine. dev/layouts checks this against the real one.
use std::collections::HashMap;

use crate::ast::*;
use crate::facts::EMPTY_ERRORS;
use crate::infer::*;
use crate::names::*;

// Some integer inside a type that does not use all its bit patterns: the valid ones run from
// `start` to `end`, wrapping around. Enums hide their discriminant in the others.
#[derive(Clone, Debug, PartialEq)]
pub struct Niche {
    pub offset: usize,
    pub size: usize,
    pub start: u128,
    pub end: u128,
}

#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub size: usize,
    pub align: usize,
    pub niche: Option<Niche>,
    pub offsets: Vec<usize>,     // of the fields, in the order they were written
    pub variants: Vec<Layout>,   // of an enum
    pub tag: Option<(usize, usize)>, // offset and size of the discriminant
    pub tags: Vec<Option<u128>>, // what each variant keeps there; None is the one whose niche it is
    pub never: bool,             // no value of this type exists
    forced: usize,               // the strictest repr(align) inside
}

#[derive(Clone, Copy, PartialEq)]
enum Shaped {
    Sized,
    MaybeUnsized,
    Prefixed(usize, usize), // after a tag of this size and alignment
}

fn round_up(n: usize, align: usize) -> usize {
    n.div_ceil(align) * align
}

fn largest(size: usize) -> u128 {
    if size >= 16 { u128::MAX } else { (1u128 << (size * 8)) - 1 }
}

impl Niche {
    fn available(&self) -> u128 {
        let max = largest(self.size);
        self.start.wrapping_sub(self.end.wrapping_add(1)) & max
    }

    // Takes `count` of the unused patterns. Returns the first of them and what is valid now.
    fn reserve(&self, count: u128) -> Option<(u128, Niche)> {
        if count > self.available() {
            return None;
        }
        let max = largest(self.size);
        let before = self.start.wrapping_sub(count) & max;
        let after = self.end.wrapping_add(count) & max;
        let at_start = (before, Niche { start: before, ..self.clone() });
        let at_end = (self.end.wrapping_add(1) & max, Niche { end: after, ..self.clone() });
        let to_end = if count == 1 {
            // One value goes where it is cheapest to compare with, except that 0 and 1 go on to 2.
            let near = |n: u128| n.min(max - n + 1);
            (self.start == 0 && self.end == 1) || near(after) < near(before)
        } else if self.start > self.end {
            true
        } else if self.start <= max - self.end {
            count > self.start
        } else {
            1 <= after && after <= self.end
        };
        Some(if to_end { at_end } else { at_start })
    }
}

fn scalar(size: usize) -> Layout {
    Layout { size, align: size.max(1), ..Layout::default() }
}

fn with_niche(size: usize, start: u128, end: u128) -> Layout {
    Layout { niche: Some(Niche { offset: 0, size, start, end }), ..scalar(size) }
}

fn is_nothing(l: &Layout) -> bool {
    l.size == 0 && l.align == 1
}

fn free(l: &Layout) -> u128 {
    match &l.niche {
        Some(n) => n.available(),
        None => 0,
    }
}

// `packed(2)`, `align(8)`: the number, if the word is there at all.
fn repr_num(repr: &[String], word: &str) -> usize {
    // Of several, the largest counts.
    let mut most = 0;
    for r in repr {
        if r == word {
            most = most.max(1);
        }
        if r.starts_with(&format!("{}(", word)) {
            most = most.max(crate::parser::int_value(&r[word.len() + 1..r.len() - 1]) as usize);
        }
    }
    most
}

fn repr_int(repr: &[String]) -> Option<String> {
    repr.iter().find(|r| is_int(r)).cloned()
}

fn is_c(repr: &[String]) -> bool {
    repr.iter().any(|r| r == "C")
}

// One arrangement of fields, large niches either first or last.
fn arrange(fields: &[Layout], repr: &[String], kind: Shaped, niche_last: bool) -> Layout {
    let pack = repr_num(repr, "packed");
    let within = |align: usize| if pack > 0 { align.min(pack) } else { align };
    let mut order: Vec<usize> = (0..fields.len()).collect();
    let fixed = is_c(repr) || repr.iter().any(|r| r == "simd") || (repr_int(repr).is_some() && kind != Shaped::Sized);
    let end = if kind == Shaped::MaybeUnsized { fields.len() - 1 } else { fields.len() };
    if !fixed && fields.len() > 1 {
        let movable = &fields[..end];
        let max_align = movable.iter().map(|f| f.align).max().unwrap_or(1);
        let max_niche = movable.iter().map(free).max().unwrap_or(0);
        let group = |f: &Layout| -> u32 {
            if pack > 0 {
                return f.align.min(pack) as u32;
            }
            let by_size = f.align.max(f.size).trailing_zeros();
            if max_niche == 0 {
                by_size
            } else if !niche_last {
                max_align.trailing_zeros().min(by_size)
            } else if free(f) == max_niche {
                f.align.trailing_zeros()
            } else {
                by_size
            }
        };
        let tail = order.split_off(end);
        if let Shaped::Prefixed(_, _) = kind {
            order.sort_by_key(|i| (group(&fields[*i]), free(&fields[*i])));
        } else {
            order.sort_by_key(|i| {
                let f = &fields[*i];
                let by_niche = if niche_last { free(f) } else { u128::MAX - free(f) };
                let inner = match &f.niche {
                    None => 0,
                    Some(n) if niche_last => usize::MAX - (f.size - n.size - n.offset),
                    Some(n) => n.offset,
                };
                (u32::MAX - group(f), by_niche, inner)
            });
        }
        order.extend(tail);
    }
    let mut out = Layout { align: 1, offsets: vec![0; fields.len()], ..Layout::default() };
    let mut offset = 0;
    if let Shaped::Prefixed(size, align) = kind {
        out.align = within(align);
        offset = round_up(size, within(align));
    }
    let mut best = 0;
    for i in order {
        let f = &fields[i];
        let align = within(f.align);
        offset = round_up(offset, align);
        out.align = out.align.max(align);
        out.forced = out.forced.max(f.forced);
        out.offsets[i] = offset;
        out.never = out.never || f.never;
        if let Some(n) = &f.niche {
            let room = n.available();
            if (niche_last && room >= best) || room > best {
                best = room;
                out.niche = Some(Niche { offset: n.offset + offset, ..n.clone() });
            }
        }
        offset += f.size;
    }
    let forced = repr_num(repr, "align");
    out.align = out.align.max(forced);
    out.forced = out.forced.max(forced);
    out.size = round_up(offset, out.align);
    out
}

fn struct_layout(fields: &[Layout], repr: &[String], kind: Shaped) -> Layout {
    let first = arrange(fields, repr, kind, false);
    if kind == Shaped::MaybeUnsized || fields.len() < 2 {
        return first;
    }
    // Enums like a niche near either edge, so if it is in the middle try the other way round.
    if let Some(n) = &first.niche {
        let (head, tail) = (n.offset, first.size - n.offset - n.size);
        if head != 0 && tail > 0 {
            let other = arrange(fields, repr, kind, true);
            if let Some(m) = &other.niche {
                if head.min(tail) > other.size - m.offset - m.size {
                    return other;
                }
            }
        }
    }
    first
}

fn absent(fields: &[Layout]) -> bool {
    fields.iter().any(|f| f.never) && fields.iter().all(is_nothing)
}

// The smallest integer that holds every discriminant, and whether it is signed.
fn tag_int(low: i128, high: i128, repr: &[String]) -> (usize, bool) {
    if let Some(int) = repr_int(repr) {
        return (int_bits(&int) as usize / 8, is_signed(&int));
    }
    let least = if is_c(repr) { 4 } else { 1 };
    let mut size: usize = 1;
    loop {
        let half = 1i128 << (size * 8 - 1);
        let fits = if low < 0 { low >= -half && high < half } else { high < half * 2 };
        if fits || size == 8 {
            return (size.max(least), low < 0);
        }
        size *= 2;
    }
}

fn enum_layout(variants: &[Vec<Layout>], discrs: &[i128], repr: &[String]) -> Layout {
    let plain = !is_c(repr) && repr_int(repr).is_none();
    let present: Vec<usize> = (0..variants.len()).filter(|i| !absent(&variants[*i])).collect();
    if plain && present.len() < 2 {
        if present.is_empty() {
            let all: Vec<Layout> = variants.iter().map(|v| struct_layout(v, &[], Shaped::Sized)).collect();
            return Layout { align: 1, never: true, tags: vec![None; variants.len()], variants: all, ..Layout::default() };
        }
        let mut out = struct_layout(&variants[present[0]], repr, Shaped::Sized);
        out.variants = variants.iter().map(|v| struct_layout(v, repr, Shaped::Sized)).collect();
        out.tags = vec![None; variants.len()];
        return out;
    }
    let tagged = tagged_layout(variants, discrs, repr);
    if !plain {
        return tagged;
    }
    match niche_layout(variants, repr) {
        Some(n) if n.size < tagged.size || (n.size == tagged.size && free(&n) > free(&tagged)) => n,
        _ => tagged,
    }
}

// All variants but the largest squeezed in around one of its niches.
fn niche_layout(variants: &[Vec<Layout>], repr: &[String]) -> Option<Layout> {
    let mut all: Vec<Layout> = variants.iter().map(|v| struct_layout(v, repr, Shaped::Sized)).collect();
    let align = all.iter().map(|v| v.align).max()?;
    let forced = all.iter().map(|v| v.forced).max()?;
    let mut big = 0;
    for (i, v) in all.iter().enumerate() {
        if v.size >= all[big].size {
            big = i;
        }
    }
    let others: Vec<usize> = (0..all.len()).filter(|i| *i != big && !absent(&variants[*i])).collect();
    let (first, last) = (*others.first()?, *others.last()?);
    let niche = all[big].niche.clone()?;
    let (start, left) = niche.reserve((last - first + 1) as u128)?;
    let size = all[big].size;
    for (i, v) in all.iter_mut().enumerate() {
        v.niche = None;
        if i == big || v.size <= niche.offset {
            continue;
        }
        let shift = round_up(niche.offset + niche.size, v.align);
        if v.size > 0 && shift + v.size > size {
            return None;
        }
        if v.size > 0 {
            for o in v.offsets.iter_mut() {
                *o += shift;
            }
        }
    }
    let max = largest(niche.size);
    let tags = (0..all.len()).map(|i| if i == big { None } else { Some(start.wrapping_add(i as u128).wrapping_sub(first as u128) & max) }).collect();
    let never = all.iter().all(|v| v.never);
    let left = if left.available() > 0 { Some(left) } else { None };
    Some(Layout { size: round_up(size, align), align, niche: left, offsets: Vec::new(), variants: all, tag: Some((niche.offset, niche.size)), tags, never, forced })
}

// The shortest range that has all of these, which may go around past zero.
fn tightest(used: &[i128], max: u128) -> (u128, u128) {
    let mut all: Vec<u128> = used.iter().map(|d| (*d as u128) & max).collect();
    all.sort();
    if all.is_empty() {
        return (0, 0);
    }
    let last = all.len() - 1;
    let mut best = (all[0], all[last]);
    let mut gap = all[0].wrapping_sub(all[last]) & max;
    if last > 0 {
        for i in 0..last {
            if all[i + 1] - all[i] > gap {
                gap = all[i + 1] - all[i];
                best = (all[i + 1], all[i]);
            }
        }
    }
    best
}

fn tagged_layout(variants: &[Vec<Layout>], discrs: &[i128], repr: &[String]) -> Layout {
    let possible = |i: &usize| is_c(repr) || !variants[*i].iter().any(|f| f.never);
    let used: Vec<i128> = (0..variants.len()).filter(possible).map(|i| discrs[i]).collect();
    let low = *used.iter().min().unwrap_or(&0);
    let high = *used.iter().max().unwrap_or(&0);
    let (min_size, _) = tag_int(low, high, repr);
    let mut prefix = min_size;
    if is_c(repr) {
        for f in variants.iter().flatten() {
            prefix = prefix.max(f.align);
        }
    }
    let mut all: Vec<Layout> = Vec::new();
    let mut start = 256;
    let mut align = 1;
    let mut size = 0;
    for v in variants {
        let l = struct_layout(v, repr, Shaped::Prefixed(min_size, prefix));
        let mut order: Vec<usize> = (0..v.len()).collect();
        order.sort_by_key(|i| l.offsets[*i]);
        // How far the first real field could move back without disturbing anything.
        if let Some(i) = order.iter().find(|i| v[**i].size > 0 || v[**i].align > 1) {
            start = start.min(v[*i].align);
        }
        align = align.max(l.align);
        size = size.max(l.size);
        all.push(l);
    }
    size = round_up(size, align);
    // Whatever would be padding after the tag makes the tag wider instead.
    let mut tag = min_size;
    if !is_c(repr) && repr_int(repr).is_none() {
        let wide = if start > 16 { min_size } else { start };
        if wide > min_size {
            tag = wide;
            for v in all.iter_mut() {
                for o in v.offsets.iter_mut() {
                    if *o <= min_size {
                        *o = tag;
                    }
                }
            }
        }
    }
    let max = largest(tag);
    let (start, end) = tightest(&used, max);
    let niche = Niche { offset: 0, size: tag, start, end };
    let niche = if niche.available() > 0 { Some(niche) } else { None };
    let tags = discrs.iter().map(|d| Some((*d as u128) & max)).collect();
    let never = !variants.is_empty() && variants.iter().all(|v| v.iter().any(|f| f.never));
    let forced = all.iter().map(|v| v.forced).max().unwrap_or(0);
    Layout { size, align, niche, offsets: Vec::new(), variants: all, tag: Some((0, tag)), tags, never, forced }
}

fn union_layout(fields: &[Layout], repr: &[String]) -> Layout {
    let pack = repr_num(repr, "packed");
    let forced = repr_num(repr, "align");
    let mut align = forced.max(1);
    for f in fields {
        align = align.max(if pack > 0 { f.align.min(pack) } else { f.align });
    }
    let size = round_up(fields.iter().map(|f| f.size).max().unwrap_or(0), align);
    Layout { size, align, offsets: vec![0; fields.len()], forced, ..Layout::default() }
}

// A struct inside some library type.
fn record(fields: Vec<Ty>) -> Ty {
    Ty::Con("struct~".to_string(), fields)
}

impl Cx {
    // Is this something only a fat pointer can point at?
    pub fn is_unsized(&self, t: &Ty) -> bool {
        match t {
            _ if is_slice(t) => true,
            Ty::Con(n, args) => match n.as_str() {
                "str" | "dynfn" | "std::CStr" | "std::Path" | "std::OsStr" => true,
                "Mutex" | "RefCell" | "Cell" | "UnsafeCell" | "RwLock" | "ManuallyDrop" | "also" => self.is_unsized(&args[0]),
                _ => {
                    if n.starts_with("dyn ") {
                        return true;
                    }
                    match self.structs.get(n) {
                        Some(s) if self.is_user(n) && !s.fields.is_empty() => {
                            // `struct Around<T>(u8, T)`: as the T is.
                            let last = &s.fields[s.fields.len() - 1];
                            if let Some(at) = s.generics.iter().position(|g| is_mark(&last.ty, &g.name)) {
                                return args.get(at).is_some_and(|x| self.is_unsized(self.root(x)));
                            }
                            let last = &self.fields_of(&s.generics, args, &vec![last.clone()])[0];
                            last != t && self.is_unsized(last)
                        }
                        _ => false,
                    }
                }
            },
            _ => false,
        }
    }

    fn pointer(&self, to: &Ty, nonnull: bool) -> Layout {
        let mut out = if nonnull { with_niche(8, 1, largest(8)) } else { scalar(8) };
        if self.is_unsized(to) {
            out.size = 16;
            // The other word is a length, or a vtable, which cannot be null either.
            if !nonnull && !is_slice(to) && !is_mark(to, "str") {
                out.niche = Some(Niche { offset: 8, size: 8, start: 1, end: largest(8) });
            }
        }
        out
    }

    fn many(&self, ts: &[Ty], busy: &mut Vec<String>) -> Result<Vec<Layout>, String> {
        let mut out = Vec::new();
        for t in ts {
            out.push(self.layout_in(t, busy)?);
        }
        Ok(out)
    }

    // An unsized type as it would be with nothing in its tail; None if that is a trait object, whose
    // alignment only the value knows.
    pub fn flexible(&self, t: &Ty) -> Option<Layout> {
        if is_slice(t) || is_con(t, "str") {
            let align = if let (true, Ty::Con(_, args)) = (is_slice(t), t) { self.layout_of(&args[0]).ok()?.align } else { 1 };
            return Some(Layout { align, ..Layout::default() });
        }
        if self.is_some_object(t) {
            return Some(Layout { align: 1, ..Layout::default() });
        }
        let Ty::Con(n, args) = t else { return None };
        let s = self.structs.get(n)?;
        if !self.is_user(n) || !self.is_unsized(t) {
            return None;
        }
        let types = self.fields_of(&s.generics, args, &s.fields);
        let mut fields = Vec::new();
        for (i, f) in types.iter().enumerate() {
            fields.push(if i + 1 == types.len() { self.flexible(f)? } else { self.layout_of(f).ok()? });
        }
        Some(struct_layout(&fields, &s.repr, Shaped::MaybeUnsized))
    }

    pub fn fields_of(&self, generics: &Vec<Generic>, args: &Vec<Ty>, fields: &Vec<FieldDef>) -> Vec<Ty> {
        if fields.is_empty() {
            return Vec::new();
        }
        let env: HashMap<String, Ty> = generics.iter().map(|g| g.name.clone()).zip(args.iter().cloned()).collect();
        fields.iter().map(|f| self.exact(&self.lower_in(&f.ty, &env))).collect()
    }

    // Is this a struct of the program's that ends in a trait object?
    pub fn is_open(&self, t: &Ty) -> bool {
        let Ty::Con(n, args) = t else { return false };
        let Some(s) = self.structs.get(n).filter(|s| self.is_user(n) && !s.fields.is_empty()) else { return false };
        let types = self.fields_of(&s.generics, args, &s.fields[s.fields.len() - 1..].to_vec());
        types[0] != *t && (self.is_some_object(&types[0]) || self.is_open(&types[0]))
    }

    fn is_some_object(&self, t: &Ty) -> bool {
        is_dyn(t) || matches!(t, Ty::Con(n, args) if n == "dynfn" || n == "ManuallyDrop" && self.is_some_object(&args[0]))
    }

    // How many structs further inside of this one the trait object is.
    pub fn depth_of_tail(&self, t: &Ty) -> usize {
        let Ty::Con(n, args) = t else { return 0 };
        let Some(s) = self.structs.get(n) else { return 0 };
        let last = &self.fields_of(&s.generics, args, &s.fields[s.fields.len() - 1..].to_vec())[0];
        if self.is_open(last) { 1 + self.depth_of_tail(last) } else { 0 }
    }

    // The offset and type of one field of a struct, union or tuple.
    pub fn field_place(&self, t: &Ty, field: &str) -> Option<(usize, Ty)> {
        let open = self.is_open(t);
        let layout = if open || self.is_unsized(t) { self.flexible(t)? } else { self.layout_of(t).ok()? };
        if let Ty::Con(n, args) = t {
            if n == "Range" && (field == "start" || field == "end") {
                return Some((layout.offsets[(field == "end") as usize], args[0].clone()));
            }
            if n == "tuple" {
                let i: usize = position(field)?.parse().ok()?;
                return Some((layout.offsets[i], args[i].clone()));
            }
            let s = self.structs.get(n).cloned()?;
            let i = s.fields.iter().position(|f| f.name == field)?;
            let types = self.fields_of(&s.generics, args, &s.fields);
            // Where a trait object begins depends on what it is.
            return if open && i + 1 == types.len() { None } else { Some((layout.offsets[i], types[i].clone())) };
        }
        None
    }

    // `t` with its marks on. The error says which type is not modelled.
    // How large a future is, and now and then a closure, depends on what rustc makes of its body. Any size does for crates that put such
    // a thing into memory of their own, as long as it is always the same one; `made_up` says that it is not rustc's.
    pub fn layout_of(&self, t: &Ty) -> Result<Layout, String> {
        let t = &identity(&unnamed(t));
        let key = show(t);
        if let Some(l) = self.layouts.borrow().get(&key) {
            return Ok(l.clone());
        }
        let around = self.guessing.replace(false);
        let l = self.layout_in(t, &mut Vec::new());
        let guess = self.guessing.get();
        self.guessing.set(around || guess);
        let l = l?;
        if guess {
            self.guessed.borrow_mut().insert(key);
            return Ok(l); // not kept: what a closure holds may come out yet
        }
        self.guessed.borrow_mut().remove(&key);
        self.layouts.borrow_mut().insert(key, l.clone());
        Ok(l)
    }

    pub fn made_up(&self, t: &Ty) -> Option<&'static str> {
        let key = show(&identity(&unnamed(t)));
        if !self.guessed.borrow().contains(&key) { None } else if key.contains("Future<") { Some("a future") } else { Some("a closure") }
    }

    fn layout_in(&self, t: &Ty, busy: &mut Vec<String>) -> Result<Layout, String> {
        let (n, args) = match t {
            Ty::Ref(x) | Ty::RefMut(x) => return Ok(self.pointer(x, true)),
            Ty::Fn(_, _) => return Ok(with_niche(8, 1, largest(8))),
            Ty::Con(n, args) if n == "fnptr" => return self.layout_in(&args[0], busy),
            _ if is_slice(t) => return Err(show(t)),
            Ty::Param(n) | Ty::Con(n, _) if n == "!" || n == NEVER => return Ok(Layout { align: 1, never: true, ..Layout::default() }),
            // std's own fields are not the ones Flame Fusion's version has.
            Ty::Con(n, args) if n.starts_with("std::arch::") => (n.clone(), args.clone()),
            Ty::Con(n, args) => (n.trim_start_matches("std::").to_string(), args.clone()),
            _ => return Err(show(t)),
        };
        if self.is_user(&n) && (!show(t).starts_with("std::") || n.starts_with("std::arch::")) {
            return self.own_layout(t, &n, &args, busy);
        }
        if is_int(&n) {
            return Ok(scalar(int_bits(&n) as usize / 8));
        }
        if n.starts_with("Atomic") && !self.is_user(&n) {
            let inner = n[6..].to_lowercase();
            return Ok(scalar(if inner == "bool" { 1 } else if inner == "ptr" { 8 } else { int_bits(&inner) as usize / 8 }));
        }
        if n.starts_with("NonZero") && args.is_empty() && !self.is_user(&n) {
            return self.layout_in(&con1("NonZero", con(&n[7..].to_lowercase())), busy);
        }
        let size = con("usize");
        let handle = con("NonNull~");
        match n.as_str() {
            "fnitem" => return Ok(Layout { align: 1, ..Layout::default() }),
            "closure" | "Future" => {
                if let Some(Ok(list)) = args.get(1).and_then(|id| self.closure_parts.get(&con_name(id))) {
                    return Ok(struct_layout(&self.many(list, busy)?, &[], Shaped::Sized));
                }
                self.guessing.set(true);
                return Ok(Layout { size: if n == "closure" { 16 } else { 64 }, align: 8, ..Layout::default() });
            }
            "f64" => return Ok(scalar(8)),
            "f32" => return Ok(scalar(4)),
            "f16" => return Ok(scalar(2)),
            "f128" => return Ok(scalar(16)),
            "bool" => return Ok(with_niche(1, 0, 1)),
            "c_void" => return Ok(with_niche(1, 0, 1)), // an enum of two in core::ffi
            "char" => return Ok(with_niche(4, 0, 0x10FFFF)),
            "Ordering" => return Ok(with_niche(1, 255, 1)),
            "()" | "PhantomData" | "PhantomPinned" | "Global" | "System" | "Given" => return Ok(Layout { align: 1, ..Layout::default() }),
            "Infallible" => return Ok(Layout { align: 1, never: true, ..Layout::default() }),
            "NonNull~" => return Ok(with_niche(8, 1, largest(8))),
            "Capacity~" => return Ok(with_niche(8, 0, largest(8) >> 1)),
            "Nanos~" => return Ok(with_niche(4, 0, 999_999_999)),
            "*ptr" => return Ok(self.pointer(&args[0], false)),
            "Box" | "kept box" | "Rc" | "Arc" | "Weak" | "ArcWeak" | "NonNull" => return Ok(self.pointer(&args[0], true)),
            "BoxIn" => {
                // (Whether it is full is for us to know.)
                let parts = vec![self.pointer(&args[0], true), self.layout_in(&unit(), busy)?, self.layout_in(&args[1], busy)?];
                return Ok(struct_layout(&parts, &[], Shaped::Sized));
            }
            "ManuallyDrop" | "Reverse" | "Wrapping" | "Saturating" | "Pin" | "AssertUnwindSafe" | "SyncView" => {
                let inner = self.layout_in(&args[0], busy)?;
                return Ok(Layout { offsets: vec![0], ..inner });
            }
            "NonZero" => {
                let inner = self.layout_in(&args[0], busy)?;
                return Ok(with_niche(inner.size, 1, largest(inner.size)));
            }
            "MaybeUninit" | "Cell" | "UnsafeCell" | "SyncUnsafeCell" => {
                let inner = self.layout_in(&args[0], busy)?;
                return Ok(Layout { offsets: vec![0], niche: None, never: false, ..inner });
            }
            "Array" => {
                let count: usize = con_name(&args[1])[1..].parse().unwrap_or(0);
                let inner = self.layout_in(&args[0], busy)?;
                let niche = if count > 0 { inner.niche.clone() } else { None };
                let size = inner.size.checked_mul(count).filter(|n| *n <= isize::MAX as usize).ok_or("values of this type are too big for the target architecture")?;
                return Ok(Layout { size, align: inner.align, niche, never: inner.never && count > 0, forced: inner.forced, ..Layout::default() });
            }
            "Cow" if !args.is_empty() => {
                let of = peel(&args[0]);
                let owned = match con_name(&of).as_str() {
                    "str" => con("String"),
                    "std::Path" => con("std::PathBuf"),
                    "std::OsStr" => con("std::OsString"),
                    "std::CStr" => return Err(show(t)),
                    _ if is_slice(&of) => con1("Vec", payload(&of)[0].clone()),
                    _ => args[0].clone(),
                };
                let variants = [self.many(&[Ty::Ref(Box::new(args[0].clone()))], busy)?, self.many(&[owned], busy)?];
                return Ok(enum_layout(&variants, &[0, 1], &[]));
            }
            "tuple" => {
                let fields = self.many(&args, busy)?;
                return Ok(struct_layout(&fields, &[], if fields.is_empty() { Shaped::Sized } else { Shaped::MaybeUnsized }));
            }
            _ => {}
        }
        if let Some(bytes) = register(&n) {
            return Ok(Layout { size: bytes, align: bytes.min(if n.starts_with('_') { 64 } else { 16 }), ..Layout::default() });
        }
        let buffer = record(vec![record(vec![handle.clone(), con("Capacity~"), unit()]), unit()]);
        let cell = |t: &Ty| con1("UnsafeCell", t.clone());
        let std = match n.as_str() {
            "Vec" => vec![buffer, size.clone()],
            "Iter" => match args.get(2).map(con_name).unwrap_or_default().as_str() {
                "vec::IntoIter" => vec![handle.clone(), size, handle, con1("*ptr", unit())],
                "slice::Iter" | "slice::IterMut" | "str::Chars" | "str::Bytes" => vec![handle, con1("*ptr", unit())],
                "option::IntoIter" => vec![con1("Option", args[0].clone())],
                _ => return Err(show(t)),
            },
            // Of ours, in the order of src/std/alloc.rs.
            "VecIn" => vec![handle, con("Capacity~"), size.clone(), args[1].clone()],
            "VecInIter" => vec![size.clone(), record(vec![handle, size.clone(), size.clone(), args[1].clone()])],
            "String" | "BinaryHeap" | "PathBuf" | "OsString" => vec![con1("Vec", con("u8"))],
            "VecDeque" => vec![size.clone(), size.clone(), buffer],
            "HashMap" | "HashSet" => vec![record(vec![con("u64"), con("u64")]), record(vec![handle, size.clone(), size.clone(), size.clone()])],
            "BTreeMap" | "BTreeSet" => vec![con1("Option", record(vec![handle, size.clone()])), size.clone()],
            "LinkedList" => vec![con1("Option", handle.clone()), con1("Option", handle), size.clone()],
            "RefCell" => vec![con1("UnsafeCell", con("isize")), cell(&args[0])],
            "OnceCell" => vec![cell(&con1("Option", args[0].clone()))],
            "Mutex" | "RwLock" => vec![con1("*ptr", unit()), con1("UnsafeCell", con("u8")), cell(&args[0])],
            "OnceLock" => vec![con1("*ptr", unit()), con1("MaybeUninit", args[0].clone())],
            "Ref" | "RefMut" | "RwLockReadGuard" => vec![con1("NonNull", args[0].clone()), handle],
            "MutexGuard" | "RwLockWriteGuard" => vec![con1("NonNull", args[0].clone()), con("bool")],
            "PeekMut" => vec![handle, con1("Option", con1("NonZero", size))],
            "Range" => vec![args[0].clone(), args[0].clone()],
            "RangeInclusive" => vec![args[0].clone(), args[0].clone(), con("bool")],
            "RangeFrom" | "RangeTo" | "RangeToInclusive" => vec![args[0].clone()],
            "RangeFull" => return Ok(Layout { align: 1, ..Layout::default() }),
            "Duration" | "Instant" | "SystemTime" => vec![con("u64"), con("Nanos~")],
            "struct~" => args.clone(),
            "Thread" => vec![con1("Rc", unit())],
            "JoinHandle" => vec![con1("Rc", unit()), con1("Rc", unit()), con1("*ptr", unit())],
            "Waker" | "RawWaker" => vec![con1("*ptr", unit()), handle],
            "ThreadId" => vec![con1("NonZero", con("u64"))],
            "Layout" => vec![size.clone(), con("Align~")],
            // A file descriptor, which is never -1.
            "OwnedFd" | "BorrowedFd" | "File" | "TcpStream" | "TcpListener" | "UdpSocket" | "UnixStream" | "UnixListener" | "UnixDatagram" | "ChildStdin" | "ChildStdout" | "ChildStderr" => {
                return Ok(with_niche(4, 0, 0xffff_fffe));
            }
            "Align~" => return Ok(with_niche(8, 1, 1u128 << 63)),
            "TypeId" | "RandomState" => vec![con("u64"), con("u64")],
            "DefaultHasher" => vec![con("u64"); 9],
            "BuildHasherDefault" => return Ok(Layout { align: 1, ..Layout::default() }),
            "ParseIntError" | "TryFromIntError" => return Ok(with_niche(1, 0, 5)),
            "ParseFloatError" | "ParseCharError" => return Ok(with_niche(1, 0, 1)),
            "Ipv4Addr" => return Ok(Layout { size: 4, align: 1, ..Layout::default() }),
            "Ipv6Addr" => return Ok(Layout { size: 16, align: 1, ..Layout::default() }),
            "AddrParseError" => return Ok(with_niche(1, 0, 5)),
            "ErrorKind" | "io::ErrorKind" => return Ok(with_niche(1, 0, 41)),
            name if EMPTY_ERRORS.contains(&name) => return Ok(Layout { align: 1, ..Layout::default() }),
            "Utf8Error" => vec![size.clone(), con1("Option", con("u8"))],
            "FromUtf8Error" => vec![con1("Vec", con("u8")), con("Utf8Error")],
            "VarError" => vec![con1("Option", con("String"))],
            "NulError" => vec![size.clone(), con1("Vec", con("u8"))],
            "SystemTimeError" => vec![con("Duration")],
            "io::Error" => return Ok(with_niche(8, 1, largest(8))),
            // Which of three it is, and a lazy list of frames.
            "Backtrace" => return Ok(Layout { size: 48, align: 8, ..with_niche(8, 0, 2) }),
            _ => Vec::new(),
        };
        if !std.is_empty() {
            let fields = self.many(&std, busy)?;
            let open = ["RefCell", "Mutex", "RwLock"].contains(&n.as_str());
            return Ok(struct_layout(&fields, &[], if open { Shaped::MaybeUnsized } else { Shaped::Sized }));
        }
        if ["IpAddr", "SocketAddr", "SocketAddrV4", "SocketAddrV6"].contains(&n.as_str()) {
            return self.own_layout(t, &con_name(t), &args, busy); // written in src/std as they are in std
        }
        if show(t).starts_with("std::") && !n.starts_with("std::arch::") {
            return Err(show(t));
        }
        self.own_layout(t, &n, &args, busy)
    }

    // Structs and enums, the program's own and Option and its like.
    fn own_layout(&self, t: &Ty, n: &String, args: &Vec<Ty>, busy: &mut Vec<String>) -> Result<Layout, String> {
        let key = show(t);
        if busy.contains(&key) {
            return Err(key);
        }
        busy.push(key.clone());
        let mut found = Err(key);
        if let Some(s) = self.structs.get(n).cloned() {
            if self.is_user(n) {
                let types = self.fields_of(&s.generics, args, &s.fields);
                let fields = self.many(&types, busy)?;
                found = Ok(if s.is_union {
                    union_layout(&fields, &s.repr)
                } else {
                    let last = s.fields.last().map(|f| con_name(&f.ty)).unwrap_or_default();
                    let open = s.generics.iter().any(|g| g.maybe_unsized && g.name == last);
                    let open = open || types.last().map(|t| self.is_unsized(t)).unwrap_or(false);
                    struct_layout(&fields, &s.repr, if open { Shaped::MaybeUnsized } else { Shaped::Sized })
                });
            }
        } else if let Some(e) = self.enums.get(n).cloned() {
            let mut variants = Vec::new();
            // `enum Thing { Only = size_of::<Thing>() as isize }`: with one variant, nothing hangs on its number.
            let discrs = if e.variants.len() == 1 && e.repr.is_empty() { vec![0] } else { self.discriminants(n) };
            for v in &e.variants {
                let types = self.fields_of(&e.generics, args, &v.fields);
                variants.push(self.many(&types, busy)?);
            }
            found = Ok(enum_layout(&variants, &discrs, &e.repr));
        }
        busy.pop();
        found
    }
}

// How many bytes a vector register holds, or several: `uint8x16x4_t`, `__m256i`, `v128`.
fn register(name: &str) -> Option<usize> {
    if name == "v128" {
        return Some(16);
    }
    if let Some(bits) = name.strip_prefix("__m") {
        return bits.trim_end_matches(|c: char| c.is_alphabetic()).parse::<usize>().ok().map(|n| n / 8);
    }
    let core = name.strip_suffix("_t")?;
    let core = core.trim_start_matches(|c: char| c.is_ascii_lowercase());
    let sizes: Vec<usize> = core.split('x').map(|n| n.parse().unwrap_or(0)).collect();
    if sizes.len() < 2 || sizes.contains(&0) { None } else { Some(sizes.iter().product::<usize>() / 8) }
}

impl Cx {
    // `mem::needs_drop`: what rustc would say, not whether Ruby has anything to do.
    pub fn has_drop_glue(&self, t: &Ty, depth: usize) -> bool {
        let (n, args) = match t {
            Ty::Con(n, args) => (n.clone(), args.clone()),
            _ => return false,
        };
        if is_int(&n) || is_float(&n) || n.starts_with("Atomic") || depth > 20 {
            return false;
        }
        match n.as_str() {
            "bool" | "char" | "()" | "str" | "*ptr" | "NonNull" | "MaybeUninit" | "ManuallyDrop" | "PhantomData" | "Ordering" | "Duration" | "Instant" | "Layout" | "fnptr" | "fnitem" => return false,
            "Array" | "Cell" | "UnsafeCell" | "RefCell" | "Reverse" | "Wrapping" | "Range" | "NonZero" => return self.has_drop_glue(&args[0], depth + 1),
            "tuple" => return args.iter().any(|a| self.has_drop_glue(a, depth + 1)),
            _ => {}
        }
        if is_slice(t) {
            return self.has_drop_glue(&args[0], depth + 1);
        }
        if self.has_impl(t, "Drop") {
            return true;
        }
        if !self.is_user(&n) && !self.enums.contains_key(&n) {
            return true;
        }
        // A union drops nothing by itself.
        !self.structs.get(&n).is_some_and(|s| s.is_union) && self.parts_of(t).iter().any(|f| self.has_drop_glue(&self.exact(f), depth + 1))
    }

    // What a struct or enum holds, all its variants together.
    pub fn exact_fields(&self, t: &Ty) -> Vec<Ty> {
        self.parts_of(t).iter().map(|t| self.exact(t)).collect()
    }

    // The same, but not which of the functions are only pointers to one.
    pub fn field_types(&self, t: &Ty) -> Vec<Ty> {
        self.parts_of(t).iter().map(|t| self.full(t)).collect()
    }

    pub fn parts_of(&self, t: &Ty) -> Vec<Ty> {
        let args = match peel(t) {
            Ty::Con(_, args) => args,
            _ => Vec::new(),
        };
        let name = con_name(t);
        if let Some(s) = self.structs.get(&name) {
            return self.fields_of(&s.generics, &args, &s.fields);
        }
        let Some(e) = self.enums.get(&name) else { return Vec::new() };
        e.variants.iter().flat_map(|v| self.fields_of(&e.generics, &args, &v.fields)).collect()
    }
}
