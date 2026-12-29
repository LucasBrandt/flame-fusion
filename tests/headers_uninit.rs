use std::mem::MaybeUninit;
#[derive(Clone, Copy, Debug)] struct H<'a> { name: &'a str, v: &'a [u8] } const E: H<'static> = H { name: "", v: b"" };
unsafe fn de<'a, 'b, T>(s: &'a mut &'b mut [T]) -> &'a mut &'b mut [MaybeUninit<T>] { let s: *mut &mut [T] = s; let s = s as *mut &mut [MaybeUninit<T>]; &mut *s }
struct Shrink<'r1, 'r2, 'a> { headers: &'r1 mut &'r2 mut [MaybeUninit<H<'a>>], n: usize }
impl<'r1, 'r2, 'a> Drop for Shrink<'r1, 'r2, 'a> { fn drop(&mut self) { let h = core::mem::replace(self.headers, &mut []); let h = unsafe { h.get_unchecked_mut(..self.n) }; *self.headers = h; } }
fn fill<'a>(h: &mut &mut [MaybeUninit<H<'a>>], names: &[&'a str]) { let mut s = Shrink { headers: h, n: 0 }; let mut iter = s.headers.iter_mut(); for n in names { let u = match iter.next() { Some(u) => u, None => break }; u.write(H { name: n, v: n.as_bytes() }); s.n += 1; } }
struct R<'h, 'b> { headers: &'h mut [H<'b>] }
impl<'h, 'b> R<'h, 'b> { fn parse(&mut self, n: &[&'b str]) { let mut h = std::mem::take(&mut self.headers); fill(unsafe { de(&mut h) }, n); self.headers = h; } }
fn main() { let mut hs = [E; 3]; { let mut r = R { headers: &mut hs[..] }; r.parse(&["a", "b"]); println!("{:?}", r.headers); } println!("{:?}", hs);
  let mut hs = [E; 3]; let mut s = &mut hs[..]; let u = unsafe { de(&mut s) }; u[1].write(H { name: "z", v: b"z" }); println!("{:?}", s[1].name); for x in unsafe { de(&mut s) }.iter_mut() { x.write(H { name: "q", v: b"" }); } println!("{:?}", hs.iter().map(|h| h.name).collect::<Vec<_>>()); }
