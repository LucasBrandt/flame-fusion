//! Flags as map keys and struct fields, impl mode for an own type, generic helpers.
use bitflags::{bitflags, bitflags_match, Flags};
use std::collections::{BTreeMap, HashSet};
use std::fmt::Debug;

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
    pub struct Components: u64 {
        const POSITION = 1 << 0;
        const VELOCITY = 1 << 1;
        const SPRITE = 1 << 2;
        const HEALTH = 1 << 3;
        const BOSS = 1 << 63;

        const MOVING = Self::POSITION.bits() | Self::VELOCITY.bits();
        #[cfg(any())]
        const NEVER = 1 << 5;
    }
}

/// A newtype we declared ourselves (e.g. for FFI); bitflags only adds methods.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Layer(u8);

bitflags! {
    impl Layer: u8 {
        const GROUND = 0b001;
        const AIR = 0b010;
        const WATER = 0b100;
    }
}

mod input {
    bitflags::bitflags! {
        #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
        pub(crate) struct Keys: usize {
            const LEFT = 1;
            const RIGHT = 2;
            const JUMP = 4;
        }
    }
}
use input::Keys;

#[derive(Debug, Clone, Default)]
struct Entity {
    name: &'static str,
    has: Components,
    x: i32,
}

fn missing<F: Flags + Copy + Debug>(have: F, need: F) -> Result<(), F> {
    let lacking = need.difference(have);
    if lacking.is_empty() { Ok(()) } else { Err(lacking) }
}

fn query<'w>(world: &'w [Entity], with: Components, without: Components) -> impl Iterator<Item = &'w Entity> {
    world.iter().filter(move |e| e.has.contains(with) && !e.has.intersects(without))
}

fn describe(layer: Layer) -> &'static str {
    bitflags_match!(layer, {
        Layer::GROUND | Layer::WATER => "swamp",
        Layer::GROUND => "ground",
        Layer::AIR => "air",
        _ => "something else",
    })
}

fn main() {
    use Components as C;
    let mut world = vec![
        Entity { name: "player", has: C::MOVING | C::SPRITE | C::HEALTH, x: 0 },
        Entity { name: "rock", has: C::POSITION | C::SPRITE, x: 5 },
        Entity { name: "dragon", has: C::all() - C::VELOCITY, x: 9 },
        Entity { name: "ghost", has: C::MOVING, x: -3 },
        Entity { name: "void", ..Default::default() },
    ];
    let names = |it: &mut dyn Iterator<Item = &Entity>| it.map(|e| e.name).collect::<Vec<_>>().join(",");
    println!("moving:    {}", names(&mut query(&world, C::MOVING, C::empty())));
    println!("invisible: {}", names(&mut query(&world, C::empty(), C::SPRITE)));
    println!("targets:   {}", names(&mut query(&world, C::HEALTH, C::VELOCITY)));

    let mut archetypes: BTreeMap<C, Vec<&str>> = BTreeMap::new();
    for e in &world {
        archetypes.entry(e.has).or_default().push(e.name);
    }
    println!("{archetypes:#?}");
    println!("distinct: {}", world.iter().map(|e| e.has).collect::<HashSet<_>>().len());

    for (tick, keys) in [Keys::RIGHT, Keys::RIGHT | Keys::JUMP, Keys::all(), Keys::empty()].into_iter().enumerate() {
        let step = keys.contains(Keys::RIGHT) as i32 - keys.contains(Keys::LEFT) as i32;
        let factor = if keys.intersects(Keys::JUMP) { 3 } else { 1 };
        world.iter_mut().filter(|e| e.has.contains(C::MOVING)).for_each(|e| e.x += step * factor);
        println!("tick {tick} {keys:?}: {:?}", world.iter().map(|e| e.x).collect::<Vec<_>>());
    }

    for layer in [Layer::GROUND, Layer::AIR, Layer::GROUND | Layer::WATER, Layer::all(), Layer(0b1000)] {
        println!("{layer:?} {} {:?} valid={}", describe(layer), layer.iter_names().map(|(n, _)| n).collect::<Vec<_>>(), Layer::from_bits(layer.0).is_some());
    }

    println!("{:?} {:?}", missing(Layer::AIR, Layer::AIR), missing(Keys::JUMP, Keys::all()));
    for e in &world {
        missing(e.has, C::POSITION | C::HEALTH).unwrap_or_else(|m| panic!("{} lacks {m:?}", e.name));
        println!("{} is complete", e.name);
    }
}
