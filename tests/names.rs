#[derive(Debug, Clone, Default)]
struct Set {
    total: i32,
    class: String,
    hash: u8,
    end: i32,
    debug: bool,
    source: i32,
    v: i32,
    method: i32,
    name: String,
}
impl Set {
    fn total(&self) -> i32 {
        total() + self.total
    }
    fn send(&self) -> i32 {
        1
    }
    fn cmp(&self, o: i32) -> bool {
        self.end == o
    }
    fn next(&self) -> i32 {
        self.v + 1
    }
    fn take(&self) -> i32 {
        size(3)
    }
    fn size(&self) -> i32 {
        size(1)
    }
    fn to_s(&self) -> String {
        "mine".into()
    }
    fn constants() -> i32 {
        4
    }
    fn define_fields() -> i32 {
        5
    }
    fn eql(&self) -> bool {
        false
    }
    fn new(name: &str) -> Set {
        Set {
            name: name.to_string(),
            ..Default::default()
        }
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn inspect(&self) -> i32 {
        3
    }
    fn release(&self) -> i32 {
        9
    }
    fn update(&mut self, end: i32) {
        self.end = end;
    }
}
fn total() -> i32 {
    100
}
fn size(n: i32) -> i32 {
    n * 2
}
fn puts(s: &str) -> String {
    format!("<{s}>")
}
fn format(n: i32) -> i32 {
    n
}
fn raise(n: i32) -> i32 {
    n + 1
}
fn p(x: i32) -> i32 {
    x
}
fn v() -> i32 {
    6
}
fn drop_it(x: i32) -> i32 {
    x
}
fn hash() -> i32 {
    8
}
struct Tuple(i32);
struct Rust {
    ruby: i32,
}
enum Process {
    Kernel,
    Object(i32),
}
struct Struct;
struct Some2;
trait Len {
    fn len(&self) -> usize;
    fn first(&self) -> i32;
    fn map(&self) -> i32;
    fn size(&self) -> i32;
    fn succ(&self) -> i32;
}
impl Len for Vec<i32> {
    fn len(&self) -> usize {
        42
    }
    fn first(&self) -> i32 {
        -1
    }
    fn map(&self) -> i32 {
        7
    }
    fn size(&self) -> i32 {
        8
    }
    fn succ(&self) -> i32 {
        0
    }
}
impl Len for i32 {
    fn len(&self) -> usize {
        1
    }
    fn first(&self) -> i32 {
        *self
    }
    fn map(&self) -> i32 {
        1
    }
    fn size(&self) -> i32 {
        2
    }
    fn succ(&self) -> i32 {
        77
    }
}
fn main() {
    let mut s = Set::new("n");
    s.class = "c".into();
    s.hash = 3;
    s.source = 4;
    s.method = 5;
    s.update(2);
    println!("{:?}", s);
    println!(
        "{} {} {} {} {} {} {} {} {} {} {} {} {}",
        s.total(),
        s.send(),
        s.cmp(2),
        s.next(),
        s.take(),
        s.size(),
        s.to_s(),
        Set::constants(),
        Set::define_fields(),
        s.eql(),
        s.name(),
        s.inspect(),
        s.release()
    );
    println!(
        "{} {} {} {} {} {} {} {}",
        s.class,
        s.hash,
        s.source,
        s.method,
        s.debug,
        puts("a"),
        format(1),
        raise(1) + p(2) + v() + drop_it(1) + hash()
    );
    let end = 1;
    let then = 2;
    let nil = end + then;
    let class = |def: i32| def + nil;
    let (_1, _2) = (5, 6);
    let puts = 3;
    let lambda = 4;
    let proc = 5;
    println!("{} {} {} {}", class(1), _1 + _2, puts, lambda + proc);
    let t = Tuple(3);
    let r = Rust { ruby: 1 };
    println!("{} {}", t.0, r.ruby);
    for k in [Process::Kernel, Process::Object(2)] {
        match k {
            Process::Kernel => println!("k"),
            Process::Object(n) => println!("{n}"),
        }
    }
    let _ = (Struct, Some2);
    let vv = vec![1, 2, 3];
    println!(
        "{} {} {} {} {}",
        Len::len(&vv),
        Len::first(&vv),
        Len::map(&vv),
        Len::size(&vv),
        vv.iter().map(|x| x + 1).sum::<i32>()
    );
    println!("{} {} {:?} {}", 5.succ(), Len::size(&5), vv.first(), vv.len());
    let 変数 = 3;
    println!("{変数} {}", r#type(2));
}
fn r#type(r#in: i32) -> i32 {
    r#in * 2
}
