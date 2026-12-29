// The column of a panic is how far to the right it is, with tabs as four and wide characters as two; column!() counts characters.
macro_rules! inner {
	($T:ident) => {
		pub fn go() -> $T {
			<$T>::MIN.isqrt()
		}
	};
}

macro_rules! each {
	($m:ident: $($T:ident)+) => { $(mod $T { $m!($T); })+ };
}

	each!(inner: i8 i32);

fn at() -> u32 {
	column!()
}

#[track_caller]
fn here() -> u32 {
	std::panic::Location::caller().column()
}

fn main() {
	use std::panic::catch_unwind as c;
    let _ = c(|| { let _ = "世世"; panic!() });
    let _ = c(|| { let _ = "éé"; panic!() });
    let _ = c(|| { let _ = "👍👍"; panic!() });
    let _ = c(|| { let _ = "éé"; panic!() });
	let _ = c(|| { let _ = "		"; panic!() });
    let _ = c(|| { let _ = "ab"; panic!() });
    let _ = c(|| { let _ = "​​"; panic!() });
    println!("{} {} {}", { let _ = "世世"; column!() }, { let _ = "👨‍👩‍👧"; column!() }, 1);
	let _ = c(|| {
			None::<i32>.unwrap()
	});
	let _ = c(|| i8::go());
	println!("{} {}", at(), here());
    /* 世 */ println!("{} {}", column!(), here());
	let _ = c(|| std::iter::repeat(1).last());
	let _ = c(|| vec![1].extract_if(5.., |_| true).count());
}
