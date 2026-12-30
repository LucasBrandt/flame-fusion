// What `stringify!` says of tokens that a macro takes out of their brackets and puts next to others: words never run
// together, and the last bracket of a repetition stands as close to what follows as it does in the macro.
macro_rules! show {
    ($($t:tt)*) => { println!("{}", stringify!($($t)*)) };
}
macro_rules! both {
    (($a:tt) ($b:tt)) => { println!("{}", stringify!($a $b)); show!([$a $b] $b $a) };
}
macro_rules! cons {
    (($a:tt) ($($b:tt)*)) => { show!(($a $($b)*)) };
}
macro_rules! word {
    (($a:tt)) => { show!($a word $a 1 $a) };
}
macro_rules! rounds {
    ($($a:tt)*) => {
        show!($(($a))*);
        show!($(($a) )*);
        show!($(($a)),* end);
        show!($([$a])*(end));
        show!($({$a})* end);
        show!($({ $a };)* end);
        show!($($a())+*);
        show!($($a [])* end);
    };
}

fn main() {
    both!((A) (B));
    both!((A ) (B));
    both!((r#fn) (as));
    both!((_) (x));
    both!((A) (1));
    both!((1) (A));
    both!((1) (2));
    both!(("a") (b));
    both!((A) ("b"));
    both!(('a) (B));
    both!((A) ('b));
    both!((+) (-));
    both!((A) ((B)));
    both!(((A)) (B));
    cons!((A) (B C));
    cons!((A) (, C));
    word!((A));
    word!((-));
    rounds!(a b);
    rounds!(a (b)c);
}
