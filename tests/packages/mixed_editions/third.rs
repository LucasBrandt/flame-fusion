trait Shown { fn shown(&self) -> String; }
impl Shown for u8 { fn shown(&self) -> String { format!("u8 {}", self) } }
pub trait Kind { fn kind(self) -> &'static str; }
impl Kind for u8 { fn kind(self) -> &'static str { "value" } }
impl<'a> Kind for &'a u8 { fn kind(self) -> &'static str { "reference" } }
fn kind<T: Kind>(x: T) -> &'static str { x.kind() }
m2015::p_item!(item2015);
#[allow(warnings)]
fn with2015() {
    println!("  m2015");
    println!("  types {} {} {}", m2015::p_type!(), m2015::p_type2!(), m2015::p_pat!(1u8));
    println!("  uses {:?} {} {} {} {}", m2015::p_group!(), m2015::p_braces!(), m2015::p_groups!(), m2015::p_glob!(), m2015::p_std!());
    println!("  mixed {} {} {} {}", m2015::p_path!(::thing::whose), m2015::p_tt!(:: thing), m2015::p_ident!(thing), m2015::p_colons!(::));
    println!("  item {} {}", item2015::go(), item2015::full());
    m2015::p_define!(inner2015); m2015::p_define_tts!(outer2015 ::thing::whose());
    println!("  defined {} {}", inner2015!(), outer2015!());
    println!("  traits {} {} {}", m2015::t_ref!(Shown, &1u8), m2015::t_box!(Shown, 2u8), m2015::t_own!(3u8));
    println!("  arrays {} {}", m2015::t_expr!([1u8]), m2015::t_nested!([1u8]));
}
m2018::p_item!(item2018);
#[allow(warnings)]
fn with2018() {
    println!("  m2018");
    println!("  types {} {} {}", m2018::p_type!(), m2018::p_type2!(), m2018::p_pat!(1u8));
    println!("  uses {:?} {} {} {} {}", m2018::p_group!(), m2018::p_braces!(), m2018::p_groups!(), m2018::p_glob!(), m2018::p_std!());
    println!("  mixed {} {} {} {}", m2018::p_path!(::thing::whose), m2018::p_tt!(:: thing), m2018::p_ident!(thing), m2018::p_colons!(::));
    println!("  item {} {}", item2018::go(), item2018::full());
    m2018::p_define!(inner2018); m2018::p_define_tts!(outer2018 ::thing::whose());
    println!("  defined {} {}", inner2018!(), outer2018!());
    println!("  traits {} {} {}", m2018::t_ref!(Shown, &1u8), m2018::t_box!(Shown, 2u8), m2018::t_own!(3u8));
    println!("  arrays {} {}", m2018::t_expr!([1u8]), m2018::t_nested!([1u8]));
}
m2021::p_item!(item2021);
#[allow(warnings)]
fn with2021() {
    println!("  m2021");
    println!("  types {} {} {}", m2021::p_type!(), m2021::p_type2!(), m2021::p_pat!(1u8));
    println!("  uses {:?} {} {} {} {}", m2021::p_group!(), m2021::p_braces!(), m2021::p_groups!(), m2021::p_glob!(), m2021::p_std!());
    println!("  mixed {} {} {} {}", m2021::p_path!(::thing::whose), m2021::p_tt!(:: thing), m2021::p_ident!(thing), m2021::p_colons!(::));
    println!("  item {} {}", item2021::go(), item2021::full());
    m2021::p_define!(inner2021); m2021::p_define_tts!(outer2021 ::thing::whose());
    println!("  defined {} {}", inner2021!(), outer2021!());
    println!("  traits {} {} {}", m2021::t_ref!(Shown, &1u8), m2021::t_box!(Shown, 2u8), m2021::t_own!(3u8));
    println!("  arrays {} {}", m2021::t_expr!([1u8]), m2021::t_nested!([1u8]));
}
m2024::p_item!(item2024);
#[allow(warnings)]
fn with2024() {
    println!("  m2024");
    println!("  types {} {} {}", m2024::p_type!(), m2024::p_type2!(), m2024::p_pat!(1u8));
    println!("  uses {:?} {} {} {} {}", m2024::p_group!(), m2024::p_braces!(), m2024::p_groups!(), m2024::p_glob!(), m2024::p_std!());
    println!("  mixed {} {} {} {}", m2024::p_path!(::thing::whose), m2024::p_tt!(:: thing), m2024::p_ident!(thing), m2024::p_colons!(::));
    println!("  item {} {}", item2024::go(), item2024::full());
    m2024::p_define!(inner2024); m2024::p_define_tts!(outer2024 ::thing::whose());
    println!("  defined {} {}", inner2024!(), outer2024!());
    println!("  traits {} {} {}", m2024::t_ref!(Shown, &1u8), m2024::t_box!(Shown, 2u8), m2024::t_own!(3u8));
    println!("  arrays {} {}", m2024::t_expr!([1u8]), m2024::t_nested!([1u8]));
}
pub fn run() { with2015(); with2018(); with2021(); with2024(); }
