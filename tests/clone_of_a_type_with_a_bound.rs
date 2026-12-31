// `where End<S>: Clone`: a bound on a whole type, whose Clone is its own.
#[derive(Debug)]
enum End<S> {
    Nothing,
    One(Vec<S>),
}

impl<S: Clone> Clone for End<S> {
    fn clone(&self) -> Self {
        println!("cloned");
        match self {
            Self::Nothing => Self::Nothing,
            Self::One(v) => Self::One(v.clone()),
        }
    }
}

impl<S> Drop for End<S> {
    fn drop(&mut self) {
        println!("dropped {}", matches!(self, End::One(_)));
    }
}

fn set<S>(out: &mut End<S>, end: &End<S>)
where
    End<S>: Clone,
{
    *out = end.clone();
    if let End::One(v) = out {
        v.clear();
    }
}

fn twice<S>(end: &End<S>) -> (End<S>, End<S>)
where
    End<S>: Clone,
{
    (end.clone(), end.to_owned())
}

fn lent<S>(end: &&End<S>) -> usize
where
    End<S>: Clone,
{
    let copy: &End<S> = end.clone();
    match copy {
        End::One(v) => v.len(),
        End::Nothing => 0,
    }
}

// Here nobody has promised the Clone, but everybody has it, and what else an End can do.
trait Size {
    fn size(&self) -> usize;
}

impl Size for End<u8> {
    fn size(&self) -> usize {
        self.count() + 100
    }
}

impl<S> End<S> {
    fn count(&self) -> usize {
        if let End::One(v) = self { v.len() } else { 0 }
    }
}

fn counted<S: Clone>(end: &End<S>) -> usize
where
    End<S>: Size,
    Vec<S>: std::fmt::Debug,
{
    let mut copy = end.clone();
    if let End::One(v) = &mut copy {
        let w = v.clone();
        v.extend(w);
        println!("{:?} {}", v, v.len());
    }
    copy.count() * 1000 + end.size()
}

fn text<S>(s: &Vec<S>) -> Vec<S>
where
    Vec<S>: Clone,
{
    let mut s2 = s.clone();
    s2.pop();
    s2
}

fn main() {
    let one = End::One(vec![1, 2, 3]);
    let mut out = End::Nothing;
    set(&mut out, &one);
    println!("{:?} {:?}", out, one);
    let (a, b) = twice(&one);
    println!("{:?} {:?} {}", a, b, lent(&&one));
    println!("{}", counted(&End::One(vec![4u8, 5])));
    let v = vec![String::from("a"), String::from("b")];
    println!("{:?} {:?}", text(&v), v);
}
