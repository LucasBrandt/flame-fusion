//! Text editor core: commands as trait objects, undo / redo with coalescing, marks that move along.

use std::any::Any;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::rc::Rc;

#[derive(Default, Debug)]
struct Document {
    text: String,
    marks: BTreeMap<char, usize>,
    revision: u64,
}

impl Document {
    fn insert(&mut self, at: usize, s: &str) {
        self.text.insert_str(at, s);
        for m in self.marks.values_mut().filter(|m| **m >= at) {
            *m += s.len();
        }
        self.revision += 1;
    }

    fn remove(&mut self, at: usize, len: usize) -> String {
        let gone: String = self.text.drain(at..at + len).collect();
        for (_, m) in self.marks.iter_mut() {
            if *m > at {
                *m = (*m).saturating_sub(len).max(at);
            }
        }
        self.revision += 1;
        gone
    }
}

trait Command: Debug {
    fn apply(&mut self, doc: &mut Document);
    fn revert(&mut self, doc: &mut Document);
    fn label(&self) -> String;
    fn try_merge(&mut self, _next: &dyn Command) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any;
}

#[derive(Debug, Clone)]
struct Insert {
    at: usize,
    text: String,
}

impl Command for Insert {
    fn apply(&mut self, doc: &mut Document) {
        doc.insert(self.at, &self.text);
    }
    fn revert(&mut self, doc: &mut Document) {
        let gone = doc.remove(self.at, self.text.len());
        debug_assert_eq!(gone, self.text);
    }
    fn label(&self) -> String {
        format!("insert {:?}", self.text)
    }
    fn try_merge(&mut self, next: &dyn Command) -> bool {
        match next.as_any().downcast_ref::<Insert>() {
            Some(n) if n.at == self.at + self.text.len() && !self.text.ends_with(char::is_whitespace) => {
                self.text += &n.text;
                true
            }
            _ => false,
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Debug)]
struct Delete {
    at: usize,
    len: usize,
    removed: Option<String>,
    marks: BTreeMap<char, usize>,
}

impl Delete {
    fn new(at: usize, len: usize) -> Self {
        Delete { at, len, removed: None, marks: BTreeMap::new() }
    }
}

impl Command for Delete {
    fn apply(&mut self, doc: &mut Document) {
        self.marks = doc.marks.clone();
        self.removed.replace(doc.remove(self.at, self.len));
    }
    fn revert(&mut self, doc: &mut Document) {
        let text = self.removed.take().expect("revert before apply");
        doc.insert(self.at, &text);
        doc.marks = std::mem::take(&mut self.marks);
    }
    fn label(&self) -> String {
        match self.removed.as_deref() {
            Some(t) => format!("delete {t:?}"),
            None => format!("delete {} bytes", self.len),
        }
    }
    fn try_merge(&mut self, next: &dyn Command) -> bool {
        // backspace runs: the next deletion ends where this one starts
        let Some(n) = next.as_any().downcast_ref::<Delete>() else { return false };
        if n.at + n.len != self.at || n.len != 1 {
            return false;
        }
        let mut joined = n.removed.clone().unwrap_or_default();
        joined.push_str(self.removed.as_deref().unwrap_or(""));
        self.removed = Some(joined);
        self.at = n.at;
        self.len += 1;
        true
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Debug)]
struct SetMark(char, usize, Option<usize>);

impl Command for SetMark {
    fn apply(&mut self, doc: &mut Document) {
        self.2 = doc.marks.insert(self.0, self.1);
    }
    fn revert(&mut self, doc: &mut Document) {
        match self.2.take() {
            Some(old) => doc.marks.insert(self.0, old),
            None => doc.marks.remove(&self.0),
        };
    }
    fn label(&self) -> String {
        format!("mark '{}'", self.0)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Debug)]
struct Batch {
    name: &'static str,
    steps: Vec<Box<dyn Command>>,
}

impl Command for Batch {
    fn apply(&mut self, doc: &mut Document) {
        for s in &mut self.steps {
            s.apply(doc);
        }
    }
    fn revert(&mut self, doc: &mut Document) {
        self.steps.iter_mut().rev().for_each(|s| s.revert(doc));
    }
    fn label(&self) -> String {
        format!("{} ({} steps)", self.name, self.steps.len())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

type Listener = Box<dyn Fn(&Document, &str)>;

#[derive(Default)]
struct Editor {
    doc: Document,
    done: Vec<Box<dyn Command>>,
    undone: Vec<Box<dyn Command>>,
    listeners: Vec<Listener>,
    saved_at: Option<usize>,
}

impl Editor {
    fn run(&mut self, cmd: impl Command + 'static) -> &mut Self {
        let mut cmd: Box<dyn Command> = Box::new(cmd);
        cmd.apply(&mut self.doc);
        self.notify(&cmd.label());
        self.undone.clear();
        if self.saved_at.is_some_and(|n| n > self.done.len()) {
            self.saved_at = None;
        }
        let at_save = self.saved_at == Some(self.done.len());
        let merged = !at_save && self.done.last_mut().is_some_and(|last| last.try_merge(&*cmd));
        if !merged {
            self.done.push(cmd);
        }
        self
    }

    fn undo(&mut self) -> bool {
        let Some(mut cmd) = self.done.pop() else { return false };
        cmd.revert(&mut self.doc);
        self.notify(&format!("undo {}", cmd.label()));
        self.undone.push(cmd);
        true
    }

    fn redo(&mut self) -> bool {
        self.undone.pop().map(|mut cmd| {
            cmd.apply(&mut self.doc);
            self.notify(&("redo ".to_string() + &cmd.label()));
            self.done.push(cmd);
        }).is_some()
    }

    fn notify(&self, what: &str) {
        for l in &self.listeners {
            l(&self.doc, what);
        }
    }

    fn save(&mut self) {
        self.saved_at = Some(self.done.len());
    }

    fn is_dirty(&self) -> bool {
        self.saved_at != Some(self.done.len())
    }

    fn replace_all(&mut self, from: &str, to: &str) -> usize {
        let hits: Vec<usize> = self.doc.text.match_indices(from).map(|(i, _)| i).collect();
        let mut steps: Vec<Box<dyn Command>> = Vec::new();
        for &at in hits.iter().rev() {
            steps.push(Box::new(Delete::new(at, from.len())));
            steps.push(Box::new(Insert { at, text: to.to_owned() }));
        }
        if !steps.is_empty() {
            self.run(Batch { name: "replace all", steps });
        }
        hits.len()
    }

    fn type_text(&mut self, s: &str) {
        for c in s.chars() {
            let at = self.doc.text.len();
            self.run(Insert { at, text: c.to_string() });
        }
    }

    fn backspace(&mut self, n: usize) {
        for _ in 0..n {
            if let Some((at, c)) = self.doc.text.char_indices().next_back() {
                self.run(Delete::new(at, c.len_utf8()));
            }
        }
    }
}

fn history(e: &Editor) {
    println!("  done:");
    for (i, c) in e.done.iter().enumerate() {
        println!("   {i}: {}{}", c.label(), if e.saved_at == Some(i + 1) { "  <- saved" } else { "" });
    }
    if !e.undone.is_empty() {
        println!("  undone: {}", e.undone.iter().rev().map(|c| c.label()).collect::<Vec<_>>().join(" | "));
    }
}

fn main() {
    let events = Rc::new(Cell::new(0usize));
    let widest = Rc::new(Cell::new(0usize));
    let mut e = Editor::default();
    e.listeners.push(Box::new({
        let events = Rc::clone(&events);
        move |_, _| events.set(events.get() + 1)
    }));
    {
        let widest = widest.clone();
        e.listeners.push(Box::new(move |d, what| {
            widest.set(widest.get().max(d.text.len()));
            if what.starts_with("undo") || what.starts_with("redo") {
                println!("    [{what}] -> {:?}", d.text);
            }
        }));
    }

    e.type_text("hello wurld");
    history(&e);
    e.backspace(4);
    e.type_text("orld");
    println!("{:?} dirty={}", e.doc.text, e.is_dirty());
    e.save();
    history(&e);
    e.run(SetMark('a', 6, None)).run(SetMark('b', 11, None)).run(Insert { at: 0, text: ">> ".into() });
    println!("{:?}", e.doc);
    println!("{} replacements", e.replace_all("o", "ooh"));
    println!("{:?}", e.doc);
    e.run(Delete::new(3, 9));
    println!("{:?}", e.doc);
    let before = e.doc.text.clone();

    let mut n = 0;
    while e.undo() {
        n += 1;
        if !e.is_dirty() {
            println!("  (back at the saved state after {n})");
        }
    }
    println!("undone {n}, text {:?}, marks {:?}", e.doc.text, e.doc.marks);
    while e.redo() {}
    println!("same again: {}", e.doc.text == before);
    assert!(!e.redo());

    e.undo();
    e.undo();
    history(&e);
    e.type_text("!");
    println!("redo after a new edit: {}", e.redo());
    e.doc.marks.clear();
    e.type_text("ß→x");
    e.backspace(2);
    println!("{:?} rev {}", e.doc.text, e.doc.revision);
    println!("{:?}", e.done.last().unwrap());
    println!("events {}, widest {}, listeners {}", events.get(), widest.get(), Rc::strong_count(&events) - 1);
}
