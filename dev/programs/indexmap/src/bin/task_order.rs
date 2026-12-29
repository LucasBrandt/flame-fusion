//! IndexSet as a worklist: topological ordering, set algebra, interning.
use indexmap::set::MutableValues;
use indexmap::{indexset, IndexMap, IndexSet};

#[derive(Default)]
struct Graph<'a> {
    deps: IndexMap<&'a str, IndexSet<&'a str>>,
}

impl<'a> Graph<'a> {
    fn parse(src: &'a str) -> Self {
        let mut g = Graph::default();
        for line in src.lines().filter(|l| !l.trim().is_empty()) {
            let (name, deps) = line.split_once(':').unwrap_or((line, ""));
            let deps: IndexSet<&str> = deps.split_whitespace().collect();
            for d in &deps {
                g.deps.entry(d).or_default();
            }
            g.deps.entry(name.trim()).or_default().extend(deps);
        }
        g
    }

    fn order(&self) -> Result<IndexSet<&'a str>, Vec<&'a str>> {
        let mut done = IndexSet::with_capacity(self.deps.len());
        while done.len() < self.deps.len() {
            let before = done.len();
            for (name, deps) in &self.deps {
                if !done.contains(name) && deps.is_subset(&done) {
                    done.insert(*name);
                }
            }
            if done.len() == before {
                return Err(self.deps.keys().copied().filter(|k| !done.contains(k)).collect());
            }
        }
        Ok(done)
    }
}

#[derive(Default)]
struct Interner(IndexSet<String>);

impl Interner {
    fn intern(&mut self, s: &str) -> usize {
        self.0.get_index_of(s).unwrap_or_else(|| self.0.insert_full(s.to_owned()).0)
    }
    fn name(&self, id: usize) -> &str {
        &self.0[id]
    }
}

fn main() {
    let g = Graph::parse("app: lib log\nlib: core alloc\nlog: core\ntests: app mock\ncore:\n");
    for (name, deps) in &g.deps {
        println!("{name:<6} <- {deps:?}");
    }
    println!("order: {:?}", g.order());

    println!("-- set algebra keeps the left order");
    let a = indexset! {"d", "b", "a", "c"};
    let b = IndexSet::from(["c", "x", "b"]);
    println!("union {:?}", a.union(&b).collect::<Vec<_>>());
    println!("intersection {:?} {:?}", a.intersection(&b).collect::<Vec<_>>(), &b & &a);
    println!("difference {:?} {:?}", a.difference(&b).collect::<Vec<_>>(), &b - &a);
    println!("symmetric {:?}, or {:?}", a.symmetric_difference(&b).collect::<Vec<_>>(), (&b | &a).len());
    println!("disjoint {} superset {}", a.is_disjoint(&indexset! {"q"}), a.is_superset(&indexset! {"a", "d"}));

    println!("-- editing");
    let mut s: IndexSet<u32> = [5, 3, 9, 3, 1, 7, 5].into_iter().collect();
    println!("{s:?} insert 3: {} insert 4: {:?}", s.insert(3), s.insert_full(4));
    println!("swap {:?} -> {s:?}", { s.swap_remove_full(&5) });
    println!("shift {} -> {s:?}", { s.shift_remove(&3) });
    s.sort_unstable_by(|a, b| b.cmp(a));
    println!("{s:?} take {:?} pop {:?}", s.clone().shift_take(&7), s.clone().pop());
    s.retain(|x| x % 3 != 0);
    println!("{:?} first {:?} last {:?} range {:?}", s, s.first(), s.last(), &s[1..]);
    println!("replace_index {:?} {:?}", s.replace_index(0, 70), s.replace_index(0, 1));
    println!("extract {:?} left {s:?}", { s.extract_if(.., |x| *x > 3).collect::<Vec<_>>() });

    let mut names: IndexSet<String> = ["Bob", "alice", "Eve"].map(String::from).into();
    names.sort_by_key(|s| s.to_lowercase());
    println!("{names:?} {:?}", names.get("Eve"));
    if let Some(v) = names.get_index_mut2(0) {
        v.shrink_to_fit();
    }

    println!("-- interner");
    let mut i = Interner::default();
    let ids: Vec<_> = "to be or not to be".split(' ').map(|w| i.intern(w)).collect();
    println!("{ids:?} {}", ids.iter().map(|&id| i.name(id)).collect::<Vec<_>>().join(" "));

    println!("-- a cycle");
    let cyclic = Graph::parse("a: b\nb: c\nc: a\nd:\ne: d");
    match cyclic.order() {
        Ok(o) => println!("{o:?}"),
        Err(stuck) => println!("stuck on {stuck:?}"),
    }
    println!("{}", i.name(ids.len()));
}
