// A macro that writes macros whose variables have the same name.
macro_rules! defmac { (@nest $name:ident ($dol:tt) => ( [$($arg:ident)*] $($b:tt)+)) => { macro_rules! $name { ($($dol $arg : expr), *) => { $($b)+ } } };
 (@nest $name:ident ($dol:tt) => ( [$($arg:ident)*] $($b:tt)+ ) $p1:pat $(, $p2:pat)*) => { defmac!{@nest $name ($dol) => ( [marg $($arg)*] match {$dol marg} { $p1 => $($b)+ } ) $($p2),* } };
 (@rev [$($a:tt)*] [$($pr:pat),*]) => { defmac!{@nest $($a)* $($pr),*} }; (@rev [$($a:tt)*] [$($pr:pat),*] $p1:pat $(, $p2:pat)*) => { defmac!{@rev [$($a)*] [$p1 $(, $pr)*] $($p2),*} };
 ($name:ident $($p1:pat),* => $r:expr) => { defmac!{@rev [$name ($) => ([] $r)] [] $($p1),*} }; }
defmac!(sub ref a, b => *a - b);
fn main() { defmac!(three x, y, z => (x, y, z)); println!("{} {:?}", sub!(5, 3), three!(1, "b", 'c')); }
