//# sync_wrapper = "1"
use std::cell::Cell;
use sync_wrapper::SyncWrapper;
fn sync<T: Sync>(_: &T) {}
fn main() {
    let mut w = SyncWrapper::new(Cell::new(5));
    sync(&w);
    w.get_mut().set(6);
    println!("{w:?}");
    println!("{}", w.into_inner().get());
}
