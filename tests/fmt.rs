// std::fmt from both sides: every flag, every trait, builders, custom writers, and failures.
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::{self, Alignment, Binary, Debug, Display, LowerExp, LowerHex, Octal, Pointer, UpperExp, UpperHex, Write};
use std::rc::Rc;

struct All(i16);
macro_rules! forward {
    ($($t:ident)*) => {$(
        impl fmt::$t for All {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(stringify!($t))?;
                f.write_char('=')?;
                fmt::$t::fmt(&self.0, f)
            }
        }
    )*};
}
forward!(Display Debug LowerHex UpperHex Binary Octal LowerExp UpperExp);

struct Flags;
impl Display for Flags {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let align = match f.align() {
            Some(Alignment::Left) => "left",
            Some(Alignment::Right) => "right",
            Some(Alignment::Center) => "center",
            None => "none",
        };
        write!(f, "[{:?} {} {:?} {:?} {} {} {} {}]", f.fill(), align, f.width(), f.precision(), f.sign_plus(), f.sign_minus(), f.alternate(), f.sign_aware_zero_pad())
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
struct Unit;
#[derive(Debug, Clone, Default)]
struct Pair(i32, f32);
#[derive(Debug, Clone)]
enum Tree {
    Leaf,
    One(Box<Tree>),
    Node { left: Rc<Tree>, r#type: &'static str, right: Option<Box<Tree>> },
}
#[derive(Debug)]
struct Deep<'a, T: Debug> {
    unit: Unit,
    pair: Pair,
    list: Vec<Option<T>>,
    map: BTreeMap<&'a str, Vec<u8>>,
    set: BTreeSet<char>,
    empty: (),
    none: Vec<u8>,
    nested: (i32, (char, &'a str), (u8,)),
    cell: RefCell<Cell<u8>>,
}

struct Manual(Vec<(String, i32)>);
impl Debug for Manual {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Manual")
            .field("list", &fmt::from_fn(|f| f.debug_list().entries(self.0.iter().map(|p| p.1)).entry(&"end").finish()))
            .field("map", &fmt::from_fn(|f| f.debug_map().entries(self.0.iter().map(|(k, v)| (k, v))).key(&1).value(&Unit).finish()))
            .field("set", &fmt::from_fn(|f| f.debug_set().entry(&'x').finish_non_exhaustive()))
            .field_with("with", |f| f.debug_tuple("T").field(&self.0.len()).field_with(|f| write!(f, "{:>4}", 7)).finish())
            .field("args", &format_args!("{}\n{}", 1, 2))
            .finish_non_exhaustive()
    }
}
struct Empties;
impl Debug for Empties {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("A").finish()?;
        f.debug_struct("B").finish_non_exhaustive()?;
        f.debug_tuple("C").finish()?;
        f.debug_tuple("").finish_non_exhaustive()?;
        f.debug_list().finish()?;
        f.debug_list().finish_non_exhaustive()?;
        f.debug_map().finish_non_exhaustive()?;
        f.debug_tuple("").field(&1).finish()?;
        f.debug_set().finish()
    }
}

// A writer that sees every piece, and has only so much room.
struct Pieces {
    seen: Vec<String>,
    room: usize,
}
impl fmt::Write for Pieces {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        if s.len() > self.room {
            return Err(fmt::Error);
        }
        self.room -= s.len();
        self.seen.push(s.to_string());
        Ok(())
    }
}

struct Upper<W: Write>(W);
impl<W: Write> Write for Upper<W> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.0.write_str(&s.to_uppercase())
    }
    fn write_char(&mut self, c: char) -> fmt::Result {
        self.0.write_str("<")?;
        self.0.write_char(c)?;
        self.0.write_str(">")
    }
}

struct Refuses(usize);
impl Display for Refuses {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for i in 0..self.0 {
            write!(f, "{i}.")?;
        }
        Err(fmt::Error)
    }
}

fn to_any(w: &mut dyn fmt::Write, x: &dyn Display) -> fmt::Result {
    write!(w, "<{x:>5}>")?;
    w.write_char('!')?;
    fmt::write(w, format_args!("{}{x}", 1))
}

fn generic<T: Display + ?Sized, U: LowerHex + Copy>(x: &T, y: U) -> String {
    struct Both<'a, T: ?Sized, U>(&'a T, U);
    impl<T: Display + ?Sized, U: LowerHex> Display for Both<'_, T, U> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            self.0.fmt(f)?;
            f.write_str("/")?;
            self.1.fmt(f)
        }
    }
    format!("{:>6}|{:<6}|{:^+6}", Both(x, y), Both(x, y), Both(x, y))
}

fn numbers() {
    println!("{:5}|{:<5}|{:^5}|{:>5}|{:*^7}|{:05}|{:+}|{:+05}|{:<05}|{:#^05}", 42, 42, 42, 42, 42, 42, 42, 42, 42, 42);
    println!("{:5}|{:<5}|{:^5}|{:05}|{:+}|{:+05}|{:#}|{:?}|{:5?}", -42i8, -42i8, -42i8, -42i8, -42i8, -42i8, -42i8, -42i8, -42i8);
    println!("{:x} {:X} {:o} {:b} {:#x} {:#X} {:#o} {:#b} {:#010x} {:010b} {:#6x}| {:<#6x}| {:+x}", 255, 255, 8, 5, 255, 255, 8, 5, 255, 5, 10, 10, 10);
    println!("{:x} {:b} {:o} {:#x} {:x?} {:#X?} {:x}", -1i8, -2i8, -1i16, -255i32, -1i64, -171i16, i128::MIN);
    println!("{:?} {:.1?} {:8.2?}| {:08.2} {:+.0} {:e} {:E} {:.3e} {:12e}| {:012e}| {:<12.1E}|", 1.0, 0.25, 2.345, -3.14159, 2.5, 1234.5, 0.00012, 123456.0, 15.0, -15.0, 9.96);
    println!("{} {:?} {} {:?} {} {:?} {}", f64::NAN, -0.0, -0.0f32, f64::INFINITY, 1e21, 1e16, 1e-7);
    println!("{:+} {:+?} {:08.3} {:>8} {:08} {:+08}", f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f32::NAN, f64::INFINITY, f64::INFINITY);
    println!("{:e} {:e} {:.2e} {:.0e} {:E} {:e} {:.3e} {:e}", 0, 1200, 1250, 15, u64::MAX, -7i8, 99999, 100u8);
    let (w, p, x) = (9, 2, 3.14159);
    println!("{:w$.p$}|{:>1$}|{:.*}|{:>1$.3}|{x:<w$.p$}|{0:.1$}|{:>width$}", x, 6, 3, x, x, x, width = 4);
    println!("{:?} {:?} {:?} {:?}", 0.1 + 0.2, 1e15, 123456789012345680.0, f32::MIN_POSITIVE);
}

fn text() {
    println!("{:5}|{:<5}|{:^5}|{:>5}|{:-^6}|{:.2}|{:5.1}|{:^5.1}|{:.0}|", "ab", "ab", "ab", "ab", "abc", "héllo", "héllo", "héllo", "x");
    println!("{:3}|{:>3}|{:^3}|{:.0}|{:?}|{:5?}|{:>6}|{:<6?}|{:.2}|", 'é', 'é', 'é', 'é', '\'', 'a', true, false, true);
    println!("{:>10?}|{:10?}|{:?}|{:?}|{:?}", "ab", "a\"b", "it's", "tab\t nl\n cr\r nul\0 bell\x07 del\x7f", "é \u{301} \u{200b} \u{a0} \u{1F600} \u{e000} \u{ff9e}");
    println!("{:?} {:?} {:?} {:?} {:?} {:?}", '"', '\n', '\u{301}', '\u{200d}', '\u{10FFFF}', 'ß');
    println!("{:10}|{:>10}|{:^10}|{:10?}|{:>10?}|{:?}", String::from("own"), Rc::new("rc"), Box::new('b'), Some("x"), None::<u8>, ());
    println!("{0} {1} {0} {name} {name:?} {{}} {{{0}}} {}", 1, 2, name = "n");
}

fn structures() {
    let tree = Tree::Node { left: Rc::new(Tree::One(Box::new(Tree::Leaf))), r#type: "t", right: None };
    println!("{tree:?}\n{tree:#?}");
    let deep = Deep {
        unit: Unit,
        pair: Pair(-1, 0.5),
        list: vec![Some("a\nb"), None],
        map: BTreeMap::from([("k", vec![1, 200]), ("", vec![])]),
        set: BTreeSet::from(['z', 'a']),
        empty: (),
        none: vec![],
        nested: (1, ('c', "s"), (9,)),
        cell: RefCell::new(Cell::new(3)),
    };
    println!("{deep:?}\n{deep:#?}\n{deep:02x?}\n{:#04X?}", deep.map);
    println!("{:5?}|{:.1?}|{:#?}", (1, 2.55, "x"), [1.25, 2.0], (1,));
    println!("{:?} {:?} {:?} {:?} {:?}", 1..5, ..=3, .., 'a'..='c', (1.5..));
    println!("{:?} {:#?}", VecDeque::from([1, 2]), Some(Some(())));
    let m = Manual(vec![("a".to_string(), 1), ("b".to_string(), -2)]);
    println!("{m:?}\n{m:#?}");
    println!("{Empties:?}\n{Empties:#?}");
    println!("{:?} {:?} {:?}", Unit::default(), Pair::default(), RefCell::new(5));
    let r = RefCell::new(1);
    let _guard = r.borrow_mut();
    println!("{r:?} {r:#?}");
}

fn traits() {
    let a = All(-300);
    println!("{a} {a:?} {a:x} {a:X} {a:b} {a:o} {a:e} {a:E} {a:#x} {a:08} {a:>+8}");
    println!("{Flags} {Flags:5} {Flags:*<+7.3} {Flags:>#} {Flags:^-} {Flags:#010.0} {Flags:é>0$}", 3);
    println!("{} {}", generic("abc", 255u8), generic(&12, -1i8));
    let mut s = String::new();
    println!("{:?} {s}", to_any(&mut s, &"é"));
    println!("{:?} {s}", to_any(&mut s, &-4.5));
    let shown: Vec<Box<dyn Debug>> = vec![Box::new(1u8), Box::new("s"), Box::new(Unit), Box::new(vec![Some(1.0)])];
    println!("{shown:?} {:#?}", shown[3]);
    let hex: [&dyn LowerHex; 2] = [&-1i8, &a];
    println!("{:x} {:#06x}", hex[0], hex[1]);
    println!("{}", [1, 2].iter().map(|x| format!("{x:03}")).collect::<Vec<_>>().join("-"));
    let p = &a.0 as *const i16;
    println!("{}", format!("{:p}", &a.0).starts_with("0x"));
}

fn writers() {
    let mut w = Pieces { seen: vec![], room: 1000 };
    write!(w, "a{}b{:>4}{:+}{:#x} {:?}{:.2}", 1, 22, 3, 255, "q\n", 1.5).unwrap();
    writeln!(w, "{:06}|{}|{:?}|{:#?}", -5, "", Some(1), Pair(1, 2.0)).unwrap();
    writeln!(w).unwrap();
    println!("{:?}", w.seen);
    let mut w = Pieces { seen: vec![], room: 6 };
    println!("{:?} {:?} {:?}", write!(w, "abc{}def", 12), write!(w, "x"), write!(w, "yz"));
    println!("{:?} {}", w.seen, w.room);
    let mut u = Upper(String::new());
    u.write_char('q').unwrap();
    write!(u, "hello {} {:?}", "wörld", 'x').unwrap();
    write!(&mut u, "{}", 'y').unwrap();
    println!("{}", u.0);
    let mut s = String::from("s:");
    let r = write!(s, "one {} two", Refuses(2));
    println!("{r:?} {s} {}", r.unwrap_err());
    println!("{:?}", std::panic::catch_unwind(|| Refuses(0).to_string()).is_err());
    println!("{:?}", std::panic::catch_unwind(|| format!("{}", Refuses(1))).is_err());
    let args = format_args!("lit").as_str();
    println!("{args:?} {:?} {}", format_args!("{}", s).as_str(), fmt::format(format_args!("{:>3}", 5)));
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    numbers();
    text();
    structures();
    traits();
    writers();
}
