#![allow(warnings)]
#[macro_use] extern crate m2015;
#[macro_use] extern crate m2018;
#[macro_use] extern crate m2021;
#[macro_use] extern crate m2024;
#[path = "../../raw.rs"] pub mod raw;
#[allow(warnings)]
pub fn run() {
    println!("edition {}", env!("CARGO_PKG_NAME"));
    let word = [stringify!(async), stringify!(await), stringify!(dyn), stringify!(try), stringify!(gen)];
    println!("{:?}", word);
    {
        use std::panic::catch_unwind;
        let n = m2015::names();
        println!(" m2015 {:?} {:?}", m2015::fields!(n), m2015::methods!(n));
        println!("  {} {:?}", m2015::locals!(), m2015::ops!());
        m2015::items!(inner);
        println!("  {:?}", inner::all());
        println!("  {} {}", inner::async::await(), inner::gen(inner::try(3)));
        println!("  {:?} {}", m2015::shown!(), m2015::labels!());
        println!("  {:?}", [m2015::word!(async), m2015::word!(await), m2015::word!(dyn), m2015::word!(try), m2015::word!(gen), m2015::word!(r#async), m2015::word!(r#gen), m2015::word!(r#dyn), m2015::word!(r#try)]);
        println!("  {:?}", [m2015::kind!(async), m2015::kind!(await), m2015::kind!(dyn), m2015::kind!(try), m2015::kind!(gen), m2015::kind!(async || await), m2015::kind!(dyn::try(gen))]);
        println!("  {:?}", [m2015::kind_ty!(async), m2015::kind_ty!(await), m2015::kind_ty!(dyn), m2015::kind_ty!(try), m2015::kind_ty!(gen), m2015::kind_ty!(dyn::try<gen>)]);
        println!("  {:?}", [m2015::kind_pat!(async), m2015::kind_pat!(await), m2015::kind_pat!(dyn), m2015::kind_pat!(try(gen)), m2015::kind_path!(gen), m2015::kind_path!(dyn::try)]);
        println!("  {:?} {:?} {:?} {:?}", m2015::mine!(m2015 kind), m2015::mine!(m2015 word), m2015::mine!(m2015 kind_ty), m2015::mine!(m2015 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2015::mine!(m2018 kind), m2015::mine!(m2018 word), m2015::mine!(m2018 kind_ty), m2015::mine!(m2018 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2015::mine!(m2021 kind), m2015::mine!(m2021 word), m2015::mine!(m2021 kind_ty), m2015::mine!(m2021 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2015::mine!(m2024 kind), m2015::mine!(m2024 word), m2015::mine!(m2024 kind_ty), m2015::mine!(m2024 kind_pat));
        println!("  {} {} {}", m2015::get!(n, async), m2015::get!(n, await), m2015::get!(n, gen));
        println!("  {} {} {}", m2015::get_tt!(n, await), m2015::get_tt!(n, dyn()), m2015::get_tt!(n, try));
        println!("  {:?}", m2015::place!());
        let said = |r: std::thread::Result<()>| match r { Ok(_) => String::new(), Err(e) => match e.downcast::<String>() { Ok(s) => *s, Err(e) => e.downcast::<&'static str>().unwrap().to_string() } };
        println!("  {}", said(catch_unwind(|| m2015::failed!())));
        println!("  {}", said(catch_unwind(|| { let await = 1; let gen = 0; m2015::failed_with!(await + gen) })));
        println!("  {}", said(catch_unwind(|| { let try = 1; let gen = 0; assert!(try < gen) })));
    }
    {
        use std::panic::catch_unwind;
        let n = m2018::names();
        println!(" m2018 {:?} {:?}", m2018::fields!(n), m2018::methods!(n));
        println!("  {} {:?}", m2018::locals!(), m2018::ops!());
        m2018::items!(inner);
        println!("  {:?}", inner::all());
        println!("  {} {}", inner::async::await(), inner::gen(inner::try(3)));
        println!("  {:?} {}", m2018::shown!(), m2018::labels!());
        println!("  {:?}", [m2018::word!(async), m2018::word!(await), m2018::word!(dyn), m2018::word!(try), m2018::word!(gen), m2018::word!(r#async), m2018::word!(r#gen), m2018::word!(r#dyn), m2018::word!(r#try)]);
        println!("  {:?}", [m2018::kind!(async), m2018::kind!(await), m2018::kind!(dyn), m2018::kind!(try), m2018::kind!(gen), m2018::kind!(async || await), m2018::kind!(dyn::try(gen))]);
        println!("  {:?}", [m2018::kind_ty!(async), m2018::kind_ty!(await), m2018::kind_ty!(dyn), m2018::kind_ty!(try), m2018::kind_ty!(gen), m2018::kind_ty!(dyn::try<gen>)]);
        println!("  {:?}", [m2018::kind_pat!(async), m2018::kind_pat!(await), m2018::kind_pat!(dyn), m2018::kind_pat!(try(gen)), m2018::kind_path!(gen), m2018::kind_path!(dyn::try)]);
        println!("  {:?} {:?} {:?} {:?}", m2018::mine!(m2015 kind), m2018::mine!(m2015 word), m2018::mine!(m2015 kind_ty), m2018::mine!(m2015 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2018::mine!(m2018 kind), m2018::mine!(m2018 word), m2018::mine!(m2018 kind_ty), m2018::mine!(m2018 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2018::mine!(m2021 kind), m2018::mine!(m2021 word), m2018::mine!(m2021 kind_ty), m2018::mine!(m2021 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2018::mine!(m2024 kind), m2018::mine!(m2024 word), m2018::mine!(m2024 kind_ty), m2018::mine!(m2024 kind_pat));
        println!("  {} {} {}", m2018::get!(n, async), m2018::get!(n, await), m2018::get!(n, gen));
        println!("  {} {} {}", m2018::get_tt!(n, await), m2018::get_tt!(n, dyn()), m2018::get_tt!(n, try));
        println!("  {:?}", m2018::place!());
        let said = |r: std::thread::Result<()>| match r { Ok(_) => String::new(), Err(e) => match e.downcast::<String>() { Ok(s) => *s, Err(e) => e.downcast::<&'static str>().unwrap().to_string() } };
        println!("  {}", said(catch_unwind(|| m2018::failed!())));
        println!("  {}", said(catch_unwind(|| { let await = 1; let gen = 0; m2018::failed_with!(await + gen) })));
        println!("  {}", said(catch_unwind(|| { let try = 1; let gen = 0; assert!(try < gen) })));
    }
    {
        use std::panic::catch_unwind;
        let n = m2021::names();
        println!(" m2021 {:?} {:?}", m2021::fields!(n), m2021::methods!(n));
        println!("  {} {:?}", m2021::locals!(), m2021::ops!());
        m2021::items!(inner);
        println!("  {:?}", inner::all());
        println!("  {} {}", inner::async::await(), inner::gen(inner::try(3)));
        println!("  {:?} {}", m2021::shown!(), m2021::labels!());
        println!("  {:?}", [m2021::word!(async), m2021::word!(await), m2021::word!(dyn), m2021::word!(try), m2021::word!(gen), m2021::word!(r#async), m2021::word!(r#gen), m2021::word!(r#dyn), m2021::word!(r#try)]);
        println!("  {:?}", [m2021::kind!(async), m2021::kind!(await), m2021::kind!(dyn), m2021::kind!(try), m2021::kind!(gen), m2021::kind!(async || await), m2021::kind!(dyn::try(gen))]);
        println!("  {:?}", [m2021::kind_ty!(async), m2021::kind_ty!(await), m2021::kind_ty!(dyn), m2021::kind_ty!(try), m2021::kind_ty!(gen), m2021::kind_ty!(dyn::try<gen>)]);
        println!("  {:?}", [m2021::kind_pat!(async), m2021::kind_pat!(await), m2021::kind_pat!(dyn), m2021::kind_pat!(try(gen)), m2021::kind_path!(gen), m2021::kind_path!(dyn::try)]);
        println!("  {:?} {:?} {:?} {:?}", m2021::mine!(m2015 kind), m2021::mine!(m2015 word), m2021::mine!(m2015 kind_ty), m2021::mine!(m2015 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2021::mine!(m2018 kind), m2021::mine!(m2018 word), m2021::mine!(m2018 kind_ty), m2021::mine!(m2018 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2021::mine!(m2021 kind), m2021::mine!(m2021 word), m2021::mine!(m2021 kind_ty), m2021::mine!(m2021 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2021::mine!(m2024 kind), m2021::mine!(m2024 word), m2021::mine!(m2024 kind_ty), m2021::mine!(m2024 kind_pat));
        println!("  {} {} {}", m2021::get!(n, async), m2021::get!(n, await), m2021::get!(n, gen));
        println!("  {} {} {}", m2021::get_tt!(n, await), m2021::get_tt!(n, dyn()), m2021::get_tt!(n, try));
        println!("  {:?}", m2021::place!());
        let said = |r: std::thread::Result<()>| match r { Ok(_) => String::new(), Err(e) => match e.downcast::<String>() { Ok(s) => *s, Err(e) => e.downcast::<&'static str>().unwrap().to_string() } };
        println!("  {}", said(catch_unwind(|| m2021::failed!())));
        println!("  {}", said(catch_unwind(|| { let await = 1; let gen = 0; m2021::failed_with!(await + gen) })));
        println!("  {}", said(catch_unwind(|| { let try = 1; let gen = 0; assert!(try < gen) })));
    }
    {
        use std::panic::catch_unwind;
        let n = m2024::names();
        println!(" m2024 {:?} {:?}", m2024::fields!(n), m2024::methods!(n));
        println!("  {} {:?}", m2024::locals!(), m2024::ops!());
        m2024::items!(inner);
        println!("  {:?}", inner::all());
        println!("  {} {}", inner::async::await(), inner::gen(inner::try(3)));
        println!("  {:?} {}", m2024::shown!(), m2024::labels!());
        println!("  {:?}", [m2024::word!(async), m2024::word!(await), m2024::word!(dyn), m2024::word!(try), m2024::word!(gen), m2024::word!(r#async), m2024::word!(r#gen), m2024::word!(r#dyn), m2024::word!(r#try)]);
        println!("  {:?}", [m2024::kind!(async), m2024::kind!(await), m2024::kind!(dyn), m2024::kind!(try), m2024::kind!(gen), m2024::kind!(async || await), m2024::kind!(dyn::try(gen))]);
        println!("  {:?}", [m2024::kind_ty!(async), m2024::kind_ty!(await), m2024::kind_ty!(dyn), m2024::kind_ty!(try), m2024::kind_ty!(gen), m2024::kind_ty!(dyn::try<gen>)]);
        println!("  {:?}", [m2024::kind_pat!(async), m2024::kind_pat!(await), m2024::kind_pat!(dyn), m2024::kind_pat!(try(gen)), m2024::kind_path!(gen), m2024::kind_path!(dyn::try)]);
        println!("  {:?} {:?} {:?} {:?}", m2024::mine!(m2015 kind), m2024::mine!(m2015 word), m2024::mine!(m2015 kind_ty), m2024::mine!(m2015 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2024::mine!(m2018 kind), m2024::mine!(m2018 word), m2024::mine!(m2018 kind_ty), m2024::mine!(m2018 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2024::mine!(m2021 kind), m2024::mine!(m2021 word), m2024::mine!(m2021 kind_ty), m2024::mine!(m2021 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2024::mine!(m2024 kind), m2024::mine!(m2024 word), m2024::mine!(m2024 kind_ty), m2024::mine!(m2024 kind_pat));
        println!("  {} {} {}", m2024::get!(n, async), m2024::get!(n, await), m2024::get!(n, gen));
        println!("  {} {} {}", m2024::get_tt!(n, await), m2024::get_tt!(n, dyn()), m2024::get_tt!(n, try));
        println!("  {:?}", m2024::place!());
        let said = |r: std::thread::Result<()>| match r { Ok(_) => String::new(), Err(e) => match e.downcast::<String>() { Ok(s) => *s, Err(e) => e.downcast::<&'static str>().unwrap().to_string() } };
        println!("  {}", said(catch_unwind(|| m2024::failed!())));
        println!("  {}", said(catch_unwind(|| { let await = 1; let gen = 0; m2024::failed_with!(await + gen) })));
        println!("  {}", said(catch_unwind(|| { let try = 1; let gen = 0; assert!(try < gen) })));
    }

}
pub mod older { m2015::old_words!($); pub fn run() { old::all() } }
