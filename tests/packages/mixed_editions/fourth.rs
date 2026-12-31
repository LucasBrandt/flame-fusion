pub struct Loud(pub &'static str);
impl Drop for Loud { fn drop(&mut self) { println!("    drop {}", self.0); } }
macro_rules! all { ($($m:ident)*) => { $(
    println!("{}", stringify!($m));
    $m::block!(async); $m::block_id!(async); $m::block_seq!(async move); $m::block_seq!(move ||);
    { let p = (Loud("a"), Loud("b")); $m::body!(p { let _x = &p.1; }); }
    { let p = (Loud("a"), Loud("b")); $m::body_seq!(p { let _x = &p.1; }); }
    { let p = (Loud("a"), Loud("b")); $m::whole_of!(move || { let _x = &p.1; }); }
)* } }
#[allow(warnings)]
pub fn run() {
    all!(m2015 m2018 m2021 m2024);
    println!("directly");
    m2015::block!(async); m2015::block_id!(async); m2015::block_seq!(async move); m2015::block_seq!(move ||);
    m2018::block!(async); m2018::block_id!(async); m2018::block_seq!(async move); m2018::block_seq!(move ||);
    m2021::block!(async); m2021::block_id!(async); m2021::block_seq!(async move); m2021::block_seq!(move ||);
    { let p = (Loud("a"), Loud("b")); m2018::body!(p { let _x = &p.1; }); }
    { let p = (Loud("a"), Loud("b")); m2018::body_seq!(p { let _x = &p.1; }); }
    { let p = (Loud("a"), Loud("b")); m2021::body_seq!(p { let _x = &p.1; }); }
    println!("calls 2015");
    { use ::m2015::*;
    { let p = (Loud("a"), Loud("b")); let f = move || use_it!(p); println!("  made"); drop(f); println!("  end"); }
    { let p = (Loud("a"), Loud("b")); let f = move || { use_it!(p) }; println!("  made"); drop(f); println!("  end"); }
    { let p = (Loud("a"), Loud("b")); let f = move || use_if!(p); println!("  made"); drop(f); println!("  end"); }
    { let p = (Loud("a"), Loud("b")); call_in!(p use_it); }
    { let p = (Loud("a"), Loud("b")); call_seq!(p use_it!(p)); }
    { let p = (Loud("a"), Loud("b")); lead_seq!(p move ||); }
    }
    println!("calls 2018");
    { use ::m2018::*;
    { let p = (Loud("a"), Loud("b")); let f = move || use_it!(p); println!("  made"); drop(f); println!("  end"); }
    { let p = (Loud("a"), Loud("b")); let f = move || { use_it!(p) }; println!("  made"); drop(f); println!("  end"); }
    { let p = (Loud("a"), Loud("b")); let f = move || use_if!(p); println!("  made"); drop(f); println!("  end"); }
    { let p = (Loud("a"), Loud("b")); call_in!(p use_it); }
    { let p = (Loud("a"), Loud("b")); call_seq!(p use_it!(p)); }
    { let p = (Loud("a"), Loud("b")); lead_seq!(p move ||); }
    }
    println!("calls 2021");
    { use ::m2021::*;
    { let p = (Loud("a"), Loud("b")); let f = move || use_it!(p); println!("  made"); drop(f); println!("  end"); }
    { let p = (Loud("a"), Loud("b")); let f = move || { use_it!(p) }; println!("  made"); drop(f); println!("  end"); }
    { let p = (Loud("a"), Loud("b")); let f = move || use_if!(p); println!("  made"); drop(f); println!("  end"); }
    { let p = (Loud("a"), Loud("b")); call_in!(p use_it); }
    { let p = (Loud("a"), Loud("b")); call_seq!(p use_it!(p)); }
    { let p = (Loud("a"), Loud("b")); lead_seq!(p move ||); }
    }
    println!("calls 2024");
    { use ::m2024::*;
    { let p = (Loud("a"), Loud("b")); let f = move || use_it!(p); println!("  made"); drop(f); println!("  end"); }
    { let p = (Loud("a"), Loud("b")); let f = move || { use_it!(p) }; println!("  made"); drop(f); println!("  end"); }
    { let p = (Loud("a"), Loud("b")); let f = move || use_if!(p); println!("  made"); drop(f); println!("  end"); }
    { let p = (Loud("a"), Loud("b")); call_in!(p use_it); }
    { let p = (Loud("a"), Loud("b")); call_seq!(p use_it!(p)); }
    { let p = (Loud("a"), Loud("b")); lead_seq!(p move ||); }
    }
}
