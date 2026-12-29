//# bytemuck = { version = "1", features = ["derive"] }
use bytemuck::{Pod, Zeroable};
#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
#[repr(C)]
struct Vertex { pos: [f32; 2], color: u32 }
fn main() {
    let v = [Vertex { pos: [1.0, 2.0], color: 0xff }, Vertex::zeroed()];
    let b: &[u8] = bytemuck::cast_slice(&v);
    println!("{b:?}");
    println!("{:?}", bytemuck::pod_read_unaligned::<Vertex>(&b[..12]) == v[0]);
    println!("{:x} {:?}", bytemuck::cast::<f32, u32>(1.0), bytemuck::try_cast_slice::<u8, u16>(&b[..3]));
    let mut a = [1u32, 2];
    bytemuck::cast_slice_mut::<u32, u8>(&mut a)[4] = 9;
    println!("{a:?} {:?}", bytemuck::bytes_of(&a[1]));
}
