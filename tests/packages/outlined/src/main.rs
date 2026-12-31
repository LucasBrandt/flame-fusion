// Modules in files of their own, wherever an item can be: what macros see of them, and where the files are.
macro_rules! which { () => { "the crate's" }; }
macro_rules! mods { ($($file:literal $name:ident),*) => { $(#[path = $file] mod $name;)* }; }

#[macro_use]
mod early { macro_rules! which_fn { () => { pub fn which_one() -> &'static str { which!() } }; } }

#[later(MODULE)]
mod module;
use pm::shown as later;
use pm::{made, shown, Shown};

#[shown(OUTER)]
mod outer {
    #[path = "../module.rs"]
    mod attr_outlined;
    mod attr_inline {}
    pub mod inner;
    pub fn check() {
        attr_outlined::hello();
        inner::hello();
    }
}

#[shown(FOO)]
fn foo() {
    #[path = "module.rs"]
    mod attr_outlined;
    mod attr_inline {}
    attr_outlined::hello();
}

#[derive(Shown)]
#[allow(dead_code)]
struct Foo(
    [u8; {
        #[path = "module.rs"]
        mod derive_outlined;
        mod derive_inline {}
        derive_outlined::SIZE
    }],
);

enum Disc {
    A = {
        #[path = "module.rs"]
        mod m;
        m::SIZE as isize
    },
}
static STATIC: usize = {
    #[path = "module.rs"]
    mod m;
    m::SIZE + 1
};
trait Has {
    const SIZE: usize = {
        #[path = "module.rs"]
        mod m;
        m::SIZE + 2
    };
}
impl Has for Foo {}
type Three = [u8; {
    #[path = "module.rs"]
    mod m;
    m::SIZE
}];

mod flat;
mods!("other/one.rs" one, "other/two.rs" two);
include!("inc/items.rs");
made!("other/three.rs" three);

#[cfg(any())]
mod missing;
#[cfg_attr(all(), path = "other/four.rs")]
mod four;

fn statements() {
    #[shown(ST)]
    mod st {
        #[path = "a.rs"]
        pub mod a;
        pub mod b {}
    }
    st::a::hello();
    println!("{ST}");

    #[derive(Shown)]
    #[allow(dead_code)]
    struct Bar([u8; {
        #[path = "module.rs"]
        mod m;
        m::SIZE
    }]);
    println!("{}", Bar::SHOWN);

    #[shown(TOP)]
    #[path = "sub/top.rs"]
    mod top;
    top::hello();
    println!("{TOP}");

    mods!("other/one.rs" one, "other/two.rs" two);
    one::hello();
    two::hello();
    made!("other/three.rs" three);
    three::hello();
    #[cfg(any())]
    mod missing;
    #[cfg(any())]
    #[path = "nowhere.rs"]
    mod missing;
    #[cfg_attr(all(), path = "other/four.rs")]
    mod four;
    four::hello();
}

fn off() {
    // The files say which of the two is there.
    #[path = "other/off.rs"]
    mod it;
    #[path = "other/on.rs"]
    mod it;
    it::hello();
    {
        #[path = "other/on.rs"]
        mod it;
        #[path = "other/off.rs"]
        mod it;
        it::hello();
    }
}

fn shadowed() {
    macro_rules! which { () => { "the function's" }; }
    mod a {
        pub fn f() -> &'static str { which!() }
        which_fn!();
    }
    macro_rules! only { () => { pub fn only() -> &'static str { "made" } }; }
    #[macro_use]
    #[path = "other/lifts.rs"]
    mod lifts;
    mod b {
        only!();
        lifted!();
    }
    println!("{} {} {} {} {}", a::f(), a::which_one(), b::only(), b::lifted(), lifts::hello());
}
fn ordered() {
    // The macro comes after the module that wants it.
    mod x {
        pub mod a {
            use super::b::later;
            later!();
        }
        mod b {
            macro_rules! later { () => { pub fn f() -> u8 { 7 } }; }
            pub(crate) use later;
        }
    }
    println!("{}", x::a::f());
}

fn passed() {
    println!("{}", stringify!({ #[path = "module.rs"] mod a; }));
    macro_rules! run { ($e:expr) => { $e }; }
    macro_rules! place { ($i:item) => { $i }; }
    run!({
        #[path = "module.rs"]
        mod a;
        a::hello()
    });
    place! { #[path = "module.rs"] mod b; }
    b::hello();
    let f = || {
        mod deep {
            #[path = "top.rs"]
            pub mod top;
            pub fn inside() {
                #[path = "m.rs"]
                mod m;
                m::hello();
            }
        }
        deep::top::hello();
        deep::inside();
    };
    f();
    if true {
        #[path = "module.rs"]
        mod c;
        c::hello();
    }
}

fn selected() {
    cfg_select! {
        any() => {
            #[path = "nowhere.rs"]
            mod sel;
        }
        _ => {
            #[shown(SEL)]
            #[path = "other/one.rs"]
            mod sel;
        }
    }
    sel::hello();
    println!("{SEL}");
}

fn needs() {
    mods!("other/needs.rs" n);
    n::hello();
}

fn defined_late() {
    macro_rules! defines { ($name:ident) => { macro_rules! $name { () => { pub fn f() -> u8 { 9 } }; } }; }
    defines!(nine);
    mod a {
        nine!();
    }
    println!("{}", a::f());
}

mod asking {
    use pm::shown;
    old::asks!(asks, "module.rs");
    pub fn check() { asks() }
}

fn main() {
    println!("{MODULE}\n{OUTER}\n{FOO}\n{}", Foo::SHOWN);
    module::hello();
    outer::check();
    foo();
    println!("{} {} {} {} {}", std::mem::size_of::<Foo>(), Disc::A as i32, STATIC, Foo::SIZE, std::mem::size_of::<Three>());
    flat::check();
    one::hello();
    two::hello();
    three::hello();
    four::hello();
    included();
    near::hello();
    statements();
    off();
    shadowed();
    ordered();
    passed();
    selected();
    needs();
    defined_late();
    old::Thing.method();
    old::part::check();
    old::deep::check();
    asking::check();
    println!("{}", crate::from_a_function!());
    println!("{}", include!("inc/value.rs"));
    let failed = std::panic::catch_unwind(|| {
        #[path = "other/panics.rs"]
        mod panics;
        panics::now()
    });
    println!("{}", failed.is_err());
}
