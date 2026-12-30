// A list of numbers looked at as numbers of another size: whole slices of it are read in one go, and must be what
// one read after the other gives.
use std::slice::{from_raw_parts, from_raw_parts_mut};

fn view<T, U>(x: &[T]) -> &[U] {
    unsafe { from_raw_parts(x.as_ptr() as *const U, std::mem::size_of_val(x) / std::mem::size_of::<U>()) }
}

fn view_mut<T, U>(x: &mut [T]) -> &mut [U] {
    unsafe { from_raw_parts_mut(x.as_mut_ptr() as *mut U, std::mem::size_of_val(x) / std::mem::size_of::<U>()) }
}

fn main() {
    let words = vec![0x0403_0201u32, 0xffff_fffe, 7, 0x8000_0000, 0x3f80_0000];
    let bytes: &[u8] = view(&words);
    println!("{:?}", bytes.to_vec());
    println!("{:?} {:?}", bytes[3..9].to_vec(), &bytes[19..]);
    println!("{:?}", view::<u32, i32>(&words).to_vec());
    println!("{:?}", view::<u32, i8>(&words)[1..7].to_vec());
    println!("{:?}", view::<u32, f32>(&words[2..]).to_vec());
    println!("{:?}", view::<u8, u16>(&bytes[2..10]).to_vec());
    println!("{:?}", bytes[4..8].to_vec() == [254, 255, 255, 255]);

    let mut out = [0u8; 12];
    out[1..9].copy_from_slice(&bytes[2..10]);
    println!("{:?}", out);
    let mut wide = [1u64, u64::MAX, 3];
    println!("{:?}", view::<u64, u32>(&wide).to_vec());
    let part: &mut [u16] = view_mut(&mut wide);
    part[1..5].copy_from_slice(&[9, 8, 7, 6]);
    println!("{:?} {:?}", part.to_vec(), wide);
    let copy = view::<u64, u8>(&wide)[..10].to_vec();
    wide[0] = 0;
    println!("{:?} {:?}", copy, view::<u64, u8>(&wide)[..10].to_vec());

    let mut room: Vec<u32> = Vec::with_capacity(4);
    unsafe {
        let p = room.as_mut_ptr() as *mut u8;
        for i in 0..8 {
            p.add(i).write(i as u8 * 3);
        }
        println!("{:?}", from_raw_parts(p, 8).to_vec());
        println!("{:?}", from_raw_parts(p.add(1), 5).to_vec());
        room.set_len(2);
    }
    println!("{:?} {:?}", room, view::<u32, u8>(&room).to_vec());
    let text = String::from("héllo wörld");
    println!("{:x?}", view::<u8, u32>(&text.as_bytes()[..8]).iter().map(|x| x.swap_bytes()).collect::<Vec<_>>());
    println!("{}", view::<bool, u8>(&[true, false, true]).to_vec().len());
}
