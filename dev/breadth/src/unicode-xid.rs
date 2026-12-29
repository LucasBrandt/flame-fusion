//# unicode-xid = "0.2"
use unicode_xid::UnicodeXID;
fn main() {
    for c in ['a', '1', '_', 'é', '木', '-', '\u{301}'] {
        println!("{c:?} {} {}", c.is_xid_start(), UnicodeXID::is_xid_continue(c));
    }
    println!("{}", unicode_xid::UNICODE_VERSION.0 > 10);
}
