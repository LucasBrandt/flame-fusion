#![allow(warnings)]
#[path = "../../raw.rs"] pub mod raw;
#[allow(warnings)]
pub fn run() {
    println!("edition {}", env!("CARGO_PKG_NAME"));
    let word = [stringify!(r#async), stringify!(r#await), stringify!(r#dyn), stringify!(r#try), stringify!(r#gen)];
    println!("{:?}", word);
    {
        use std::panic::catch_unwind;
        let n = m2015::names();
        println!(" m2015 {:?} {:?}", m2015::fields!(n), m2015::methods!(n));
        println!("  {} {:?}", m2015::locals!(), m2015::ops!());
        m2015::items!(inner);
        println!("  {:?}", inner::all());
        println!("  {} {}", inner::r#async::r#await(), inner::r#gen(inner::r#try(3)));
        println!("  {:?} {}", m2015::shown!(), m2015::labels!());
        println!("  {:?}", [m2015::word!(r#async), m2015::word!(r#await), m2015::word!(r#dyn), m2015::word!(r#try), m2015::word!(r#gen), m2015::word!(r#async), m2015::word!(r#gen), m2015::word!(r#dyn), m2015::word!(r#try)]);
        println!("  {:?}", [m2015::kind!(r#async), m2015::kind!(r#await), m2015::kind!(r#dyn), m2015::kind!(r#try), m2015::kind!(r#gen), m2015::kind!(r#async || r#await), m2015::kind!(r#dyn::r#try(r#gen))]);
        println!("  {:?}", [m2015::kind_ty!(r#async), m2015::kind_ty!(r#await), m2015::kind_ty!(r#dyn), m2015::kind_ty!(r#try), m2015::kind_ty!(r#gen), m2015::kind_ty!(r#dyn::r#try<r#gen>)]);
        println!("  {:?}", [m2015::kind_pat!(r#async), m2015::kind_pat!(r#await), m2015::kind_pat!(r#dyn), m2015::kind_pat!(r#try(r#gen)), m2015::kind_path!(r#gen), m2015::kind_path!(r#dyn::r#try)]);
        println!("  {:?} {:?} {:?} {:?}", m2015::mine!(m2015 kind), m2015::mine!(m2015 word), m2015::mine!(m2015 kind_ty), m2015::mine!(m2015 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2015::mine!(m2018 kind), m2015::mine!(m2018 word), m2015::mine!(m2018 kind_ty), m2015::mine!(m2018 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2015::mine!(m2021 kind), m2015::mine!(m2021 word), m2015::mine!(m2021 kind_ty), m2015::mine!(m2021 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2015::mine!(m2024 kind), m2015::mine!(m2024 word), m2015::mine!(m2024 kind_ty), m2015::mine!(m2024 kind_pat));
        println!("  {} {} {}", m2015::get!(n, r#async), m2015::get!(n, r#await), m2015::get!(n, r#gen));
        println!("  {} {} {}", m2015::get_tt!(n, r#await), m2015::get_tt!(n, r#dyn()), m2015::get_tt!(n, r#try));
        println!("  {:?}", m2015::place!());
        let said = |r: std::thread::Result<()>| match r { Ok(_) => String::new(), Err(e) => match e.downcast::<String>() { Ok(s) => *s, Err(e) => e.downcast::<&'static str>().unwrap().to_string() } };
        println!("  {}", said(catch_unwind(|| m2015::failed!())));
        println!("  {}", said(catch_unwind(|| { let r#await = 1; let r#gen = 0; m2015::failed_with!(r#await + r#gen) })));
        println!("  {}", said(catch_unwind(|| { let r#try = 1; let r#gen = 0; assert!(r#try < r#gen) })));
    }
    {
        use std::panic::catch_unwind;
        let n = m2018::names();
        println!(" m2018 {:?} {:?}", m2018::fields!(n), m2018::methods!(n));
        println!("  {} {:?}", m2018::locals!(), m2018::ops!());
        m2018::items!(inner);
        println!("  {:?}", inner::all());
        println!("  {} {}", inner::r#async::r#await(), inner::r#gen(inner::r#try(3)));
        println!("  {:?} {}", m2018::shown!(), m2018::labels!());
        println!("  {:?}", [m2018::word!(r#async), m2018::word!(r#await), m2018::word!(r#dyn), m2018::word!(r#try), m2018::word!(r#gen), m2018::word!(r#async), m2018::word!(r#gen), m2018::word!(r#dyn), m2018::word!(r#try)]);
        println!("  {:?}", [m2018::kind!(r#async), m2018::kind!(r#await), m2018::kind!(r#dyn), m2018::kind!(r#try), m2018::kind!(r#gen), m2018::kind!(r#async || r#await), m2018::kind!(r#dyn::r#try(r#gen))]);
        println!("  {:?}", [m2018::kind_ty!(r#async), m2018::kind_ty!(r#await), m2018::kind_ty!(r#dyn), m2018::kind_ty!(r#try), m2018::kind_ty!(r#gen), m2018::kind_ty!(r#dyn::r#try<r#gen>)]);
        println!("  {:?}", [m2018::kind_pat!(r#async), m2018::kind_pat!(r#await), m2018::kind_pat!(r#dyn), m2018::kind_pat!(r#try(r#gen)), m2018::kind_path!(r#gen), m2018::kind_path!(r#dyn::r#try)]);
        println!("  {:?} {:?} {:?} {:?}", m2018::mine!(m2015 kind), m2018::mine!(m2015 word), m2018::mine!(m2015 kind_ty), m2018::mine!(m2015 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2018::mine!(m2018 kind), m2018::mine!(m2018 word), m2018::mine!(m2018 kind_ty), m2018::mine!(m2018 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2018::mine!(m2021 kind), m2018::mine!(m2021 word), m2018::mine!(m2021 kind_ty), m2018::mine!(m2021 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2018::mine!(m2024 kind), m2018::mine!(m2024 word), m2018::mine!(m2024 kind_ty), m2018::mine!(m2024 kind_pat));
        println!("  {} {} {}", m2018::get!(n, r#async), m2018::get!(n, r#await), m2018::get!(n, r#gen));
        println!("  {} {} {}", m2018::get_tt!(n, r#await), m2018::get_tt!(n, r#dyn()), m2018::get_tt!(n, r#try));
        println!("  {:?}", m2018::place!());
        let said = |r: std::thread::Result<()>| match r { Ok(_) => String::new(), Err(e) => match e.downcast::<String>() { Ok(s) => *s, Err(e) => e.downcast::<&'static str>().unwrap().to_string() } };
        println!("  {}", said(catch_unwind(|| m2018::failed!())));
        println!("  {}", said(catch_unwind(|| { let r#await = 1; let r#gen = 0; m2018::failed_with!(r#await + r#gen) })));
        println!("  {}", said(catch_unwind(|| { let r#try = 1; let r#gen = 0; assert!(r#try < r#gen) })));
    }
    {
        use std::panic::catch_unwind;
        let n = m2021::names();
        println!(" m2021 {:?} {:?}", m2021::fields!(n), m2021::methods!(n));
        println!("  {} {:?}", m2021::locals!(), m2021::ops!());
        m2021::items!(inner);
        println!("  {:?}", inner::all());
        println!("  {} {}", inner::r#async::r#await(), inner::r#gen(inner::r#try(3)));
        println!("  {:?} {}", m2021::shown!(), m2021::labels!());
        println!("  {:?}", [m2021::word!(r#async), m2021::word!(r#await), m2021::word!(r#dyn), m2021::word!(r#try), m2021::word!(r#gen), m2021::word!(r#async), m2021::word!(r#gen), m2021::word!(r#dyn), m2021::word!(r#try)]);
        println!("  {:?}", [m2021::kind!(r#async), m2021::kind!(r#await), m2021::kind!(r#dyn), m2021::kind!(r#try), m2021::kind!(r#gen), m2021::kind!(r#async || r#await), m2021::kind!(r#dyn::r#try(r#gen))]);
        println!("  {:?}", [m2021::kind_ty!(r#async), m2021::kind_ty!(r#await), m2021::kind_ty!(r#dyn), m2021::kind_ty!(r#try), m2021::kind_ty!(r#gen), m2021::kind_ty!(r#dyn::r#try<r#gen>)]);
        println!("  {:?}", [m2021::kind_pat!(r#async), m2021::kind_pat!(r#await), m2021::kind_pat!(r#dyn), m2021::kind_pat!(r#try(r#gen)), m2021::kind_path!(r#gen), m2021::kind_path!(r#dyn::r#try)]);
        println!("  {:?} {:?} {:?} {:?}", m2021::mine!(m2015 kind), m2021::mine!(m2015 word), m2021::mine!(m2015 kind_ty), m2021::mine!(m2015 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2021::mine!(m2018 kind), m2021::mine!(m2018 word), m2021::mine!(m2018 kind_ty), m2021::mine!(m2018 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2021::mine!(m2021 kind), m2021::mine!(m2021 word), m2021::mine!(m2021 kind_ty), m2021::mine!(m2021 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2021::mine!(m2024 kind), m2021::mine!(m2024 word), m2021::mine!(m2024 kind_ty), m2021::mine!(m2024 kind_pat));
        println!("  {} {} {}", m2021::get!(n, r#async), m2021::get!(n, r#await), m2021::get!(n, r#gen));
        println!("  {} {} {}", m2021::get_tt!(n, r#await), m2021::get_tt!(n, r#dyn()), m2021::get_tt!(n, r#try));
        println!("  {:?}", m2021::place!());
        let said = |r: std::thread::Result<()>| match r { Ok(_) => String::new(), Err(e) => match e.downcast::<String>() { Ok(s) => *s, Err(e) => e.downcast::<&'static str>().unwrap().to_string() } };
        println!("  {}", said(catch_unwind(|| m2021::failed!())));
        println!("  {}", said(catch_unwind(|| { let r#await = 1; let r#gen = 0; m2021::failed_with!(r#await + r#gen) })));
        println!("  {}", said(catch_unwind(|| { let r#try = 1; let r#gen = 0; assert!(r#try < r#gen) })));
    }
    {
        use std::panic::catch_unwind;
        let n = m2024::names();
        println!(" m2024 {:?} {:?}", m2024::fields!(n), m2024::methods!(n));
        println!("  {} {:?}", m2024::locals!(), m2024::ops!());
        m2024::items!(inner);
        println!("  {:?}", inner::all());
        println!("  {} {}", inner::r#async::r#await(), inner::r#gen(inner::r#try(3)));
        println!("  {:?} {}", m2024::shown!(), m2024::labels!());
        println!("  {:?}", [m2024::word!(r#async), m2024::word!(r#await), m2024::word!(r#dyn), m2024::word!(r#try), m2024::word!(r#gen), m2024::word!(r#async), m2024::word!(r#gen), m2024::word!(r#dyn), m2024::word!(r#try)]);
        println!("  {:?}", [m2024::kind!(r#async), m2024::kind!(r#await), m2024::kind!(r#dyn), m2024::kind!(r#try), m2024::kind!(r#gen), m2024::kind!(r#async || r#await), m2024::kind!(r#dyn::r#try(r#gen))]);
        println!("  {:?}", [m2024::kind_ty!(r#async), m2024::kind_ty!(r#await), m2024::kind_ty!(r#dyn), m2024::kind_ty!(r#try), m2024::kind_ty!(r#gen), m2024::kind_ty!(r#dyn::r#try<r#gen>)]);
        println!("  {:?}", [m2024::kind_pat!(r#async), m2024::kind_pat!(r#await), m2024::kind_pat!(r#dyn), m2024::kind_pat!(r#try(r#gen)), m2024::kind_path!(r#gen), m2024::kind_path!(r#dyn::r#try)]);
        println!("  {:?} {:?} {:?} {:?}", m2024::mine!(m2015 kind), m2024::mine!(m2015 word), m2024::mine!(m2015 kind_ty), m2024::mine!(m2015 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2024::mine!(m2018 kind), m2024::mine!(m2018 word), m2024::mine!(m2018 kind_ty), m2024::mine!(m2018 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2024::mine!(m2021 kind), m2024::mine!(m2021 word), m2024::mine!(m2021 kind_ty), m2024::mine!(m2021 kind_pat));
        println!("  {:?} {:?} {:?} {:?}", m2024::mine!(m2024 kind), m2024::mine!(m2024 word), m2024::mine!(m2024 kind_ty), m2024::mine!(m2024 kind_pat));
        println!("  {} {} {}", m2024::get!(n, r#async), m2024::get!(n, r#await), m2024::get!(n, r#gen));
        println!("  {} {} {}", m2024::get_tt!(n, r#await), m2024::get_tt!(n, r#dyn()), m2024::get_tt!(n, r#try));
        println!("  {:?}", m2024::place!());
        let said = |r: std::thread::Result<()>| match r { Ok(_) => String::new(), Err(e) => match e.downcast::<String>() { Ok(s) => *s, Err(e) => e.downcast::<&'static str>().unwrap().to_string() } };
        println!("  {}", said(catch_unwind(|| m2024::failed!())));
        println!("  {}", said(catch_unwind(|| { let r#await = 1; let r#gen = 0; m2024::failed_with!(r#await + r#gen) })));
        println!("  {}", said(catch_unwind(|| { let r#try = 1; let r#gen = 0; assert!(r#try < r#gen) })));
    }

}
pub mod older { m2015::old_words!($); pub fn run() { old::all() } }
