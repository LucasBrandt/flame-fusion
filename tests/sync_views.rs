// std::sync::SyncView, which lets a value be shared that has nothing shared about it.
use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::Debug;
use std::pin::{pin, Pin};
use std::sync::SyncView;
use std::thread;

fn needs_sync<T: Sync + ?Sized>(_: &T) {}
fn twice(mut f: impl FnMut() -> i32) -> i32 {
    f() + f()
}
struct Holder {
    view: SyncView<Cell<i32>>,
    maybe: SyncView<Option<String>>,
}
struct Loud(i32);
impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}
fn shown(x: &dyn Debug) -> String {
    format!("{x:?}")
}

fn main() {
    let mut v = SyncView::new(Cell::new(1));
    needs_sync(&v);
    v.as_mut().set(5);
    let six = v.as_mut().get() + 1;
    v.as_mut().set(six);
    println!("{}", v.into_inner().get());

    let mut n = 3;
    let view = SyncView::from_mut(&mut n);
    *view.as_mut() += 1;
    println!("{} {:?}", view.as_ref(), view);
    println!("{n}");
    let mut words = vec!["a".to_string()];
    SyncView::from_mut(&mut words).as_mut().push("b".to_string());
    println!("{words:?}");
    let mut part = [1, 2, 3];
    let view = SyncView::from_mut(&mut part[1..]);
    view.as_mut()[0] = 9;
    println!("{:?} {part:?}", part.len());

    let mut h = Holder { view: SyncView::from(Cell::new(7)), maybe: SyncView::new(Some("x".to_string())) };
    // This is SyncView's as_mut, and then Option's.
    if let Some(s) = h.maybe.as_mut().as_mut() {
        s.push('!');
    }
    println!("{:?} {}", h.maybe.as_ref(), h.view.as_mut().replace(8));
    thread::scope(|s| {
        let h = &h;
        s.spawn(move || println!("{:?}", h.maybe.as_ref().as_deref()));
    });
    println!("{:?}", h.maybe.into_inner().map(|s| s.len()));

    let calls = Cell::new(0);
    println!("{}", twice(SyncView::new(|| { calls.set(calls.get() + 1); calls.get() })));
    let mut p = pin!(4);
    let mut q = SyncView::from_pin_mut(p.as_mut());
    *q.as_mut().as_pin_mut() += 1;
    println!("{}", *q.as_ref().as_pin_ref().get_ref());
    println!("{p}");
    let plain = Pin::new(&mut SyncView::new(1)).as_pin_mut().get_mut().to_owned();
    println!("{plain}");

    let a = SyncView::new(1);
    let b = a;
    println!("{} {} {:?}", a == b, a < SyncView::new(2), a.cmp(&b));
    println!("{:#?} {:?}", a, SyncView::<Vec<i32>>::default().into_inner());
    println!("{}", shown(&a.into_inner()));
    println!("{}", std::any::type_name::<SyncView<Option<i32>>>());
    println!("{}", size_of::<SyncView<(u8, u32)>>());
    let l = SyncView::new(Loud(1));
    let moved = l;
    println!("end of l");
    drop(moved);
    let mut kept = SyncView::new(Loud(2));
    *kept.as_mut() = Loud(3);
    let mut by_name: HashMap<SyncView<i32>, i32> = HashMap::new();
    by_name.insert(SyncView::new(1), 2);
    println!("{:?}", by_name.get(&SyncView::new(1)));
}
