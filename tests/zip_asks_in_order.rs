use std::collections::VecDeque;
use std::fmt::Debug;
fn seen(tag: &'static str) -> impl Fn(i32) -> i32 + Clone {
    move |x| {
        print!(" {tag}{x}");
        x
    }
}
fn show<I: Iterator>(name: &str, mk: impl Fn() -> I)
where
    I::Item: Debug,
{
    println!("{name}");
    let mut i = mk();
    println!(
        " next {:?} {:?} {:?} left {:?}",
        i.next(),
        i.nth(1),
        i.next(),
        i.size_hint()
    );
    println!(" rest {:?}", i.collect::<Vec<_>>());
    println!(" all {:?}", mk().collect::<Vec<_>>());
    println!(" count {}", mk().count());
    println!(" last {:?}", mk().last());
    let mut i = mk();
    let r = i.by_ref().take(2).fold(0, |a, _| a + 1);
    println!(" by_ref {r} {:?}", i.next());
    println!(" skip {:?}", mk().skip(2).next());
    println!(" step {:?}", mk().step_by(2).collect::<Vec<_>>());
    let mut i = mk();
    println!(" any {} {:?}", i.any(|_| true), i.next());
    let mut i = mk();
    println!(" find {:?} {:?}", i.position(|_| false), i.next());
    println!(" chain {:?}", mk().chain(mk()).nth(3));
    println!(" enum {:?}", mk().enumerate().nth(1));
    let mut p = mk().peekable();
    println!(" peek {:?} {:?}", p.peek().is_some(), p.next());
}
fn back<I: DoubleEndedIterator + ExactSizeIterator + Clone>(name: &str, mk: impl Fn() -> I)
where
    I::Item: Debug,
{
    show(name, &mk);
    let mut i = mk();
    println!(
        " back {:?} {:?} {:?} {}",
        i.next_back(),
        i.next(),
        i.nth_back(0),
        i.len()
    );
    let c = i.clone();
    println!(" clone {:?} {:?}", c.collect::<Vec<_>>(), i.next());
    println!(" rev {:?}", mk().rev().collect::<Vec<_>>());
    println!(" rfold {}", mk().rfold(0, |a, _| a * 2 + 1));
    println!(" rposition {:?}", mk().rposition(|_| true));
}
#[derive(Debug, PartialEq)]
struct C(i32);
impl Clone for C {
    fn clone(&self) -> C {
        print!(" c{}", self.0);
        C(self.0)
    }
}
fn main() {
    let v = vec![1, 2, 3, 4, 5];
    let w = [10, 20, 30];
    let q: VecDeque<i32> = (0..4).collect();
    let cs = [C(1), C(2), C(3), C(4)];
    back("map long", || {
        v.iter()
            .copied()
            .map(seen("a"))
            .zip(w.iter().copied().map(seen("b")))
    });
    back("map short", || {
        w.iter()
            .copied()
            .map(seen("a"))
            .zip(v.iter().copied().map(seen("b")))
    });
    back("into", || {
        v.clone()
            .into_iter()
            .map(seen("a"))
            .zip(w.into_iter().map(seen("b")))
    });
    back("mixed", || {
        v.iter()
            .copied()
            .map(seen("a"))
            .zip(w.into_iter().map(seen("b")))
    });
    back("range", || (0..5).map(seen("a")).zip((0..3).map(seen("b"))));
    back("deque", || {
        q.iter()
            .copied()
            .map(seen("a"))
            .zip(v.iter().copied().map(seen("b")).fuse())
    });
    back("cloned", || cs.iter().cloned().zip(w.iter()));
    back("cloned second", || w.iter().zip(cs.iter().cloned()));
    back("copied", || {
        v.iter().copied().zip(w.iter().copied().enumerate())
    });
    back("chunks", || {
        v.chunks(2).map(|c| c.len()).zip(v.chunks_exact(1))
    });
    back("rev", || {
        v.iter()
            .rev()
            .copied()
            .map(seen("a"))
            .zip(w.iter().copied().map(seen("b")))
    });
    back("three", || {
        v.iter()
            .copied()
            .map(seen("a"))
            .zip(w.iter().copied().map(seen("b")))
            .zip((0..4).map(seen("c")))
    });
    back("skip", || {
        v.iter()
            .copied()
            .map(seen("a"))
            .skip(2)
            .zip(w.iter().copied().map(seen("b")).skip(1))
    });
    show("bytes", || {
        "abcde"
            .bytes()
            .map(|b| b as i32)
            .map(seen("a"))
            .zip(w.iter().copied().map(seen("b")))
    });
    show("chars", || {
        ('a'..'f')
            .map(|c| c as i32)
            .map(seen("a"))
            .zip(w.iter().copied().map(seen("b")))
    });
    show("closed", || {
        (0..=4).map(seen("a")).zip(w.iter().copied().map(seen("b")))
    });
    show("windows", || {
        v.windows(2)
            .map(|x| seen("a")(x[0]))
            .zip(w.iter().copied().map(seen("b")))
    });
    show("wide", || {
        (0..5u128)
            .map(|x| seen("a")(x as i32))
            .zip(w.iter().copied().map(seen("b")))
    });
    let mut m = [1, 2, 3];
    for (a, b) in m.iter_mut().zip(v.iter()) {
        *a += b;
    }
    println!("{m:?}");
    let mut a = [1, 2, 3, 4];
    a.iter_mut()
        .zip([5, 6, 7].iter())
        .rev()
        .for_each(|(a, b)| *a *= b);
    println!("{a:?}");
    let z = v.iter().zip(w.iter());
    println!("{z:?}");
    let z = v.clone().into_iter().zip(w);
    println!("{z:?}");
    let (mut a, mut b) = (v.iter(), w.iter());
    a.by_ref().zip(b.by_ref()).for_each(drop);
    println!("{:?} {:?}", a.next(), b.next());
}
