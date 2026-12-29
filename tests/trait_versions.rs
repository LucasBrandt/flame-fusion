// One type can be a `P<i64>` and a `P<String>`, also behind a trait object or an `impl P<T>`.
mod objects {
    trait P<T> { fn get(&self) -> T; }
    struct K;
    impl P<i64> for K { fn get(&self) -> i64 { 1 } }
    impl P<String> for K { fn get(&self) -> String { "s".into() } }
    impl P<char> for K { fn get(&self) -> char { 'c' } }
    fn a() -> impl P<i64> { K }
    fn b() -> Box<dyn P<String>> { Box::new(K) }
    fn show<T: std::fmt::Debug>(p: &dyn P<T>) -> String { format!("{:?}", p.get()) }
    pub fn main() {
        println!("{}", a().get() + 1);
        println!("{}", b().get().len());
        println!("{} {} {}", show::<char>(&K), show::<String>(&K), show::<i64>(&K));
    }
}

mod supers {
    trait P<T> { fn parse(&self, i: i32) -> Option<T>; fn many(&self) -> Vec<T> { self.parse(1).into_iter().collect() } }
    trait Named<X>: P<Vec<X>> { fn name(&self) -> String; }
    struct K;
    impl P<i64> for K { fn parse(&self, i: i32) -> Option<i64> { Some(i as i64) } }
    struct L; impl P<Vec<char>> for L { fn parse(&self, i: i32) -> Option<Vec<char>> { Some(i.to_string().chars().collect()) } }
    impl Named<char> for L { fn name(&self) -> String { "l".into() } }
    fn lit() -> impl P<i64> { K }
    fn boxed() -> Box<dyn P<i64>> { Box::new(K) }
    fn named() -> Box<dyn Named<char>> { Box::new(L) }
    pub fn main() {
        println!("{} {}", lit().parse(12).unwrap().count_ones(), boxed().parse(3).map(|x| x.pow(2)).unwrap());
        let n = named();
        let first = n.parse(456).unwrap();
        println!("{} {}", first.last().unwrap().is_ascii_digit(), n.name());
        for x in n.many() { println!("{}", x.len()); }
        let all: Vec<Box<dyn P<i64>>> = vec![Box::new(K), boxed()];
        println!("{}", all.iter().map(|p| p.parse(5).unwrap().abs()).sum::<i64>());
    }
}

mod opaque {
    trait Step: Sized { fn go(self) -> String; fn twice<X: std::fmt::Display>(self, x: X) -> String { format!("{}{x}", self.go()) } }
    struct A; struct W<S>(S);
    impl Step for A { fn go(self) -> String { "a".into() } }
    impl<S: Step> Step for W<S> { fn go(self) -> String { format!("w{}", self.0.go()) } }
    impl Step for String { fn go(self) -> String { self } }
    fn mk() -> impl Step { A }
    fn st() -> impl Step { String::from("st") }
    pub fn main() {
        println!("{}", mk().twice(3)); println!("{}", mk().twice("x")); println!("{}", st().twice(1.5));

    }
}

mod combinators {
    type R<'a, T> = Result<(T, &'a str), &'a str>;
    trait Parser<'a, T>: Sized {
        fn parse(&self, input: &'a str) -> R<'a, T>;
        fn then<U, P: Parser<'a, U>>(self, next: P) -> impl Parser<'a, (T, U)> {
            move |input| { let (a, rest) = self.parse(input)?; let (b, rest) = next.parse(rest)?; Ok(((a, b), rest)) }
        }
        fn separated<S, P: Parser<'a, S>>(self, sep: P) -> impl Parser<'a, Vec<T>> {
            move |input: &'a str| {
                let mut out = vec![]; let mut rest = input;
                while let Ok((x, r)) = self.parse(rest) { out.push(x); rest = r; match sep.parse(rest) { Ok((_, r)) => rest = r, Err(_) => break } }
                Ok((out, rest))
            }
        }
    }
    impl<'a, T, F: Fn(&'a str) -> R<'a, T>> Parser<'a, T> for F { fn parse(&self, input: &'a str) -> R<'a, T> { self(input) } }
    fn lit<'a>(w: &'static str) -> impl Parser<'a, &'a str> + Clone { move |i: &'a str| i.strip_prefix(w).map(|r| (&i[..w.len()], r)).ok_or(i) }
    pub fn main() {
        let pair = lit("a").then(lit("="));
        let (pairs, rest) = pair.separated(lit(",")).parse("a=,a=x").unwrap();
        for (k, v) in pairs.into_iter().map(|(k, v)| (v, k)) { println!("{k}{v}"); }
        println!("{rest}");
    }
}

mod functions {
    trait P<'a, T>: Sized {
        fn run(&self, i: &'a str) -> Option<(T, &'a str)>;
        fn map<U, F: Fn(T) -> U>(self, f: F) -> Map<Self, F, T> { Map(self, f, std::marker::PhantomData) }
        fn dy(self) -> Box<dyn Fn(&'a str) -> Option<(T, &'a str)> + 'a> where Self: 'a { Box::new(move |i| self.run(i)) }
    }
    struct Map<P, F, T>(P, F, std::marker::PhantomData<fn(T)>);
    impl<'a, T, U, Q: P<'a, T>, F: Fn(T) -> U> P<'a, U> for Map<Q, F, T> { fn run(&self, i: &'a str) -> Option<(U, &'a str)> { self.0.run(i).map(|(t, r)| ((self.1)(t), r)) } }
    impl<'a, T, F: Fn(&'a str) -> Option<(T, &'a str)>> P<'a, T> for F { fn run(&self, i: &'a str) -> Option<(T, &'a str)> { self(i) } }
    fn number(i: &str) -> Option<(u32, &str)> { let n = i.chars().take_while(|c| c.is_ascii_digit()).count(); i[..n].parse().ok().map(|x| (x, &i[n..])) }
    fn word(i: &str) -> Option<(&str, &str)> { i.split_once(' ') }
    pub fn main() {
        println!("{:?}", number.map(|n| n.to_string() + "!").run("12ab"));
        println!("{:?}", word.map(str::to_uppercase).map(|s| s.len()).run("ab cd"));
        let all = [number.map(|n| n + 1).map(|n| n.to_string()).dy(), word.map(|w| w.repeat(2)).dy()];
        for p in &all { println!("{:?}", p.run("7 up")); }
    }
}

mod outputs {
    use std::ops::{Add, Index};
    #[derive(Debug, Clone, Copy, PartialEq, Default)] struct A(i32);
    #[derive(Debug, Clone, Copy, PartialEq, Default)] struct B(f64);
    impl Add for A { type Output = A; fn add(self, o: A) -> Self::Output { A(self.0 + o.0) } }
    impl Add<B> for A { type Output = B; fn add(self, o: B) -> Self::Output { let z: Self::Output = Default::default(); println!("{:?}", Self::Output::default()); B(self.0 as f64 + o.0 + z.0) } }
    impl Add<i32> for A { type Output = (i32, String); fn add(self, o: i32) -> Self::Output { (o + self.0, "x".into()) } }
    struct V(Vec<i32>);
    impl Index<usize> for V { type Output = i32; fn index(&self, i: usize) -> &Self::Output { &self.0[i] } }
    impl Index<std::ops::Range<usize>> for V { type Output = [i32]; fn index(&self, i: std::ops::Range<usize>) -> &Self::Output { &self.0[i] } }
    impl Index<&str> for V { type Output = str; fn index(&self, i: &str) -> &Self::Output { if i.is_empty() { "none" } else { "some" } } }
    trait Conv<T> { type Out: std::fmt::Debug + Default; fn conv(&self, t: T) -> Self::Out; }
    impl Conv<u8> for A { fn conv(&self, _: u8) -> Self::Out { Self::Out::default() } type Out = Vec<u8>; }
    impl Conv<char> for A { fn conv(&self, _: char) -> Self::Out { Self::Out::default() } type Out = Option<u8>; }
    impl TryFrom<i32> for B { type Error = String; fn try_from(i: i32) -> Result<Self, Self::Error> { Err(i.to_string()) } }
    impl TryFrom<char> for B { type Error = char; fn try_from(i: char) -> Result<Self, Self::Error> { Err(i) } }
    pub fn main() {
        println!("{:?} {:?} {:?}", A(1) + A(2), A(1) + B(0.5), A(1) + 7);
        let v = V(vec![1, 2, 3]);
        println!("{} {:?} {}", v[1], &v[1..3], &v["q"]);
        println!("{:?} {:?}", A(1).conv(1u8), A(1).conv('c'));
        println!("{:?} {:?}", B::try_from(3), B::try_from('c'));
    }
}

mod matrix {
    use std::ops::Mul;
    #[derive(Clone, Copy, Debug)]
    struct M<T, const R: usize, const C: usize>([[T; C]; R]);
    impl<T: Copy, const R: usize, const C: usize> M<T, R, C> {
        fn cells(&self) -> impl Iterator<Item = &T> + '_ { self.0.iter().flatten() }
    }
    impl<const R: usize, const C: usize> Mul<M<f64, R, C>> for f64 {
        type Output = M<f64, R, C>;
        fn mul(self, m: M<f64, R, C>) -> M<f64, R, C> { M(m.0.map(|r| r.map(|x| x * self))) }
    }
    impl<T: Copy + Mul<Output = T> + std::iter::Sum, const R: usize, const K: usize, const C: usize> Mul<M<T, K, C>> for M<T, R, K> {
        type Output = M<T, R, C>;
        fn mul(self, o: M<T, K, C>) -> Self::Output { M(std::array::from_fn(|r| std::array::from_fn(|c| (0..K).map(|k| self.0[r][k] * o.0[k][c]).sum()))) }
    }
    impl<const R: usize, const C: usize> std::ops::Sub for M<f64, R, C> { type Output = Self; fn sub(self, o: Self) -> Self { M(std::array::from_fn(|r| std::array::from_fn(|c| self.0[r][c] - o.0[r][c]))) } }
    pub fn main() {
        let m = M([[2.0, 1.0], [-3.0, -1.0]]);
        let x = M([[1.0], [2.0]]);
        let check = m * x - M([[1.0], [2.0]]);
        println!("{}", check.cells().all(|e| e.abs() < 9.0));
        println!("{:?}", 0.5 * m);
    }
}

fn main() {
    objects::main();
    supers::main();
    opaque::main();
    combinators::main();
    functions::main();
    outputs::main();
    matrix::main();
}
