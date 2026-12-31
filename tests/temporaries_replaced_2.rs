use std::cell::RefCell;
struct Temp<T>(T, u8);
struct Bang(&'static str);
impl Drop for Bang { fn drop(&mut self) { println!("drop {}", self.0); } }
fn add<T>(n: u8, f: &mut Temp<T>, m: u8) { f.1 += n * m; }
fn other<'a>(f: &mut &'a mut Temp<Bang>, to: &'a mut Temp<Bang>) { *f = to; f.1 += 1; }
fn text(f: &mut &mut String) { f.push(')'); }
fn looks(c: &RefCell<Option<Temp<Bang>>>, f: &mut Temp<Bang>) { f.1 += 1; println!("{} {}", c.try_borrow().is_err(), f.1); }
fn main() {
    // `&mut` of what comes out of a guard that is kept, which is not that guard.
    let f = RefCell::new(Some(Temp(Bang("one"), 2)));
    add(2, &mut f.borrow_mut().as_mut().unwrap(), 3);
    let h = |k| add(2, &mut f.borrow_mut().as_mut().unwrap(), k);
    h(3); h(4);
    println!("{}", f.borrow().as_ref().unwrap().1);
    let mut b = Temp(Bang("two"), 5);
    other(&mut f.borrow_mut().as_mut().unwrap(), &mut b);
    println!("{} {}", f.borrow().as_ref().unwrap().1, b.1);
    looks(&f, &mut f.borrow_mut().as_mut().unwrap());
    let g = |c: &RefCell<Option<Temp<Bang>>>| looks(c, &mut c.borrow_mut().as_mut().unwrap());
    g(&f);
    looks(&f, &mut f.borrow_mut().as_mut().unwrap_or(&mut Temp(Bang(") = ("), 1)));
    println!("{}", f.try_borrow_mut().is_ok());
    let s = RefCell::new(vec![String::from("(")]);
    text(&mut s.borrow_mut().iter_mut().next().unwrap());
    text(&mut s.borrow_mut().last_mut().unwrap());
    println!("{:?}", s);
}
