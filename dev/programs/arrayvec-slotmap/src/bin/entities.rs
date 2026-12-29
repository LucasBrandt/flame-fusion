//! A tiny entity store with stable keys and fixed-size inventories.
use arrayvec::{ArrayString, ArrayVec};
use slotmap::{new_key_type, SecondaryMap, SlotMap};

new_key_type! { struct EntityId; }

#[derive(Debug, Clone, Default)]
struct Entity {
    name: ArrayString<8>,
    bag: ArrayVec<Item, 3>,
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum Item {
    Sword,
    Apple(u8),
}

fn main() {
    let mut world: SlotMap<EntityId, Entity> = SlotMap::with_key();
    let mut health: SecondaryMap<EntityId, i32> = SecondaryMap::new();
    let [ann, bob] = ["ann", "bob"].map(|n| world.insert(Entity { name: ArrayString::from(n).unwrap(), ..Default::default() }));
    health.insert(ann, 10);
    health.insert(bob, 7);
    for item in [Item::Sword, Item::Apple(2), Item::Apple(1), Item::Sword] {
        if let Err(e) = world[ann].bag.try_push(item) {
            println!("{e}: {:?}", e.element());
        }
    }
    println!("{:?}", world[ann]);
    world[ann].bag.retain(|i| !matches!(i, Item::Apple(n) if *n > 1));
    println!("{:?} full={} room={}", world[ann].bag, world[ann].bag.is_full(), world[ann].bag.remaining_capacity());
    println!("{:?}", world.remove(bob).map(|e| e.name));
    println!("{:?} {}", world.get(bob).is_none(), world.contains_key(ann));
    let cid = world.insert(Entity::default());
    println!("{} {}", world.len(), cid != bob);
    for (id, hp) in &mut health {
        if world.contains_key(id) {
            *hp *= 2;
        }
    }
    println!("{:?} {:?} {:?}", health.get(ann), health.get(bob), health.get(cid));
    println!("{:?}", world.values().map(|e| e.name.len()).sum::<usize>());
    let mut s = ArrayString::<5>::new();
    for c in "héllo!".chars() {
        if s.try_push(c).is_err() {
            println!("no room for {c:?} in {s:?}");
        }
    }
    let v: ArrayVec<i32, 4> = (1..=4).collect();
    let arr: [i32; 4] = v.into_inner().unwrap();
    println!("{arr:?} {}", s.to_uppercase());
}
