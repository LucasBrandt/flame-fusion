// The macros that turn source into values: stringify!, concat!, line!, include!, matches! and friends.
#[macro_use]
mod inner {
    #[macro_export]
    macro_rules! show {
        ($e:expr) => { println!("{} = {:?}", stringify!($e), $e) };
        ($($t:tt)*) => { println!("tts: {}", stringify!($($t)*)) };
    }
    pub fn path() -> &'static str {
        module_path!()
    }
}

macro_rules! place {
    () => { (line!(), column!()) };
}
macro_rules! names {
    ($($name:ident: $t:ty = $v:expr),* $(,)?) => {
        [$((stringify!($name), stringify!($t), stringify!($v), format!("{:?}", { let x: $t = $v; x }))),*]
    };
}

#[derive(Debug)]
enum E {
    A(i32),
    B { x: u8 },
}

fn parse(s: &str) -> Result<i32, std::num::ParseIntError> {
    let n = r#try!(s.parse::<i32>());
    Ok(n + 1)
}

cfg_select! {
    windows => { fn os() -> &'static str { "windows" } }
    any(unix, target_os = "wasi") => {
        const NAME: &str = "unix-like";
        fn os() -> &'static str { NAME }
    }
    _ => { fn os() -> &'static str { "other" } }
}

fn main() {
    println!("{}", stringify!(a+b * c , d;e . f(x , y) [ 1,2 ] {a} { } -> :: <T> 'a' "s\n" r#"raw"# 0x1F 1_000u8 1.5e3 b'x' &&x #[attr] if (a) let (b) !x));
    println!("{}", stringify!(Vec < u8 >));
    println!("{}|{}", stringify!(), stringify!(  x   =>   y  ));
    show!(1+1);
    show!(vec![1,2].len()  as u8);
    show!("q\"uote".len() * 2);
    show!(let x = 5 ;);
    for (n, t, v, x) in names!(a: Vec<u8> = vec![1u8, 2], b: Option<&str> = Some("z"), c: (i32, bool) = (-1, !true)) {
        println!("{n}: {t} = {v} -> {x}");
    }
    println!("{:?} {:?}", concat!("a", 'b', 1, 2.5, true, -3, 0xff, 1_000u32, concat!("n", stringify!(x y))), concat!());
    println!(concat!("fmt {}", " {:>", 4, "}"), 1, 2);
    println!("{} {}", line!(), column!());
    println!("{:?} {:?}", place!(), /* 🎉 */ place!());
    let at = (
        line!(),
            column!(),
    );
    println!("{at:?} {} {}", file!().ends_with("text_macros.rs"), inner::path().ends_with("::inner"));
    println!("{:?}", include_str!("data/note.txt"));
    println!("{:?} {}", &include_bytes!("data/note.txt")[13..], include_bytes!("data/note.txt").len());
    println!("{:?}", include!("data/expr.in"));
    println!("{:?} {}", option_env!("FLAME_FUSION_NO_SUCH_VARIABLE"), env!("PATH").is_empty());
    println!("{} {}", matches!(E::A(3), E::A(n) if n > 2), matches!('c', 'a'..='b' | 'd'));
    std::assert_matches!(E::B { x: 1 }, E::B { x: 0..=1 });
    let caught = std::panic::catch_unwind(|| std::assert_matches!(E::A(1), E::B { .. } | E::A(2..), "msg {}", 5));
    println!("{}", caught.is_err());
    println!("{:?} {}", parse("41"), parse("x").is_err());
    println!("{} {}", os(), cfg_select! { target_pointer_width = "64" => 64, _ => 32 });
    let kind = cfg_select! {
        not(debug_assertions) => { "release" }
        _ => {{ let s = "debug"; s }}
    };
    println!("{kind} {} {}", cfg!(debug_assertions), cfg!(any(windows, all(unix, not(target_endian = "big")))));
    let (a, b) = dbg!(1 + 1, "x");
    println!("{a}{b}{:?}", dbg!(vec![dbg!(a) * 2]));
    dbg!();
    println!("{{}} {{{}}} {:?}", 1, "{}");
    eprintln!("not shown");
    std::println!("{}", std::format!("{}", std::concat!(1, 2)));
}
