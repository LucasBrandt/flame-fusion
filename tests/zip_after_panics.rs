use std::panic::*;
fn run<I: DoubleEndedIterator + ExactSizeIterator>(name: &str, mut it: I, steps: &str)
where
    I::Item: std::fmt::Debug,
{
    print!("{name}:");
    for s in steps.chars() {
        let r = catch_unwind(AssertUnwindSafe(|| match s {
            'f' => it.next(),
            'b' => it.next_back(),
            _ => it.nth(1),
        }));
        print!(" {:?}/{}", r.ok(), it.len());
    }
    println!();
}
fn bad(at: i32, tag: &'static str) -> impl FnMut(&i32) -> i32 {
    let mut on = true;
    move |x| {
        print!(" {tag}{x}");
        if on && *x == at {
            on = false;
            resume_unwind(Box::new(()))
        }
        *x
    }
}
fn main() {
    let (a, b, c) = ([1, 2, 3, 4, 5], [11, 12, 13, 14], [21, 22, 23]);
    for at in 1..6 {
        for steps in ["ffff", "bbbb", "fbfb", "bfbf", "nbf", "bnf"] {
            run("map a", a.iter().map(bad(at, "a")).zip(b.iter()), steps);
            run("map b", b.iter().zip(a.iter().map(bad(at, "a"))), steps);
            run(
                "both",
                a.iter().map(bad(at, "a")).zip(b.iter().map(bad(12, "b"))),
                steps,
            );
            run(
                "nested",
                a.iter()
                    .map(bad(at, "a"))
                    .zip(b.iter().copied())
                    .zip(c.iter().map(bad(22, "c"))),
                steps,
            );
            run(
                "skip",
                a.iter()
                    .map(bad(at, "a"))
                    .skip(1)
                    .zip(b.iter().map(bad(13, "b")).enumerate()),
                steps,
            );
            run(
                "vec",
                a.to_vec()
                    .into_iter()
                    .map(move |x| bad(at, "v")(&x))
                    .zip(b.iter()),
                steps,
            );
            run(
                "general",
                a.iter()
                    .map(bad(at, "a"))
                    .rev()
                    .zip(b.iter().map(bad(13, "b"))),
                steps,
            );
            run(
                "chunks",
                a.chunks(2).map(|c| bad(at, "k")(&c[0])).zip(b.iter()),
                steps,
            );
        }
    }
}
