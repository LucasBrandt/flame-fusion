// A few items out of a long list, copied while the list goes on changing: the copy keeps what was there.
use std::collections::VecDeque;

fn main() {
    let mut long: Vec<u32> = (0..5000).collect();
    let mut kept = Vec::new();
    for i in (0..4990).step_by(499) {
        let few = long[i..i + 8].to_vec();
        long[i + 3] = 1_000_000 + i as u32;
        kept.push((few, long[i..i + 5].to_vec()));
        long[i + 4] = 0;
    }
    println!("{:?}", kept);

    // On both sides of every length at which it might be done in another way.
    for n in [0, 1, 3, 4, 5, 77, 78, 79, 200] {
        let copy = long[4000..4000 + n].to_vec();
        long[4000] += 1;
        let sum: u32 = copy.iter().sum();
        println!("{} {} {:?}", copy.len(), sum, copy.first());
    }
    println!("{:?} {:?}", &long[4992..], long[5000..].to_vec());

    let mut texts: Vec<String> = (0..1000).map(|i| format!("t{i}")).collect();
    let some = texts[10..15].to_vec();
    texts[12].push('!');
    println!("{:?} {:?}", some, &texts[10..15]);

    let mut ring: VecDeque<u16> = (0..1000).collect();
    for i in 0..300 {
        let x = ring.pop_front().unwrap();
        ring.push_back(x + i);
    }
    ring.make_contiguous();
    let part = ring.as_slices().0[697..705].to_vec();
    ring[700] = 7;
    println!("{:?} {:?}", part, ring.range(697..705).collect::<Vec<_>>());

    let mut bytes = vec![b'a'; 3000];
    let word: [u8; 8] = bytes[100..108].try_into().unwrap();
    bytes[101] = b'z';
    std::str::from_utf8_mut(&mut bytes[100..106]).unwrap().make_ascii_uppercase();
    println!("{:?} {}", word, String::from_utf8_lossy(&bytes[98..110]));

    let caught = std::panic::catch_unwind(move || long[4998..5002].to_vec());
    println!("{}", caught.is_err());
}
