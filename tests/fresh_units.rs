use std::cmp::Ordering;
use std::fmt::{self, Debug, Display, LowerExp};
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::ops::{Add, Div, Mul, Sub};

trait Unit: 'static {
    const SYMBOL: &'static str;
    const FACTOR: f64 = 1.0;
    type Dimension: Dimension;
}
trait Dimension {
    type Base: Unit<Dimension = Self>;
}

struct Length;
struct Time;
struct Velocity;

macro_rules! units {
    ($($name:ident: $dim:ident, $sym:literal, $factor:expr;)*) => {
        $(#[derive(Debug, Clone, Copy)] enum $name {}
        impl Unit for $name { const SYMBOL: &'static str = $sym; const FACTOR: f64 = $factor; type Dimension = $dim; })*
    };
}
units! {
    Meter: Length, "m", 1.0;
    Kilometer: Length, "km", 1000.0;
    Mile: Length, "mi", 1609.344;
    Second: Time, "s", 1.0;
    Hour: Time, "h", 3600.0;
    MetersPerSecond: Velocity, "m/s", 1.0;
    Mph: Velocity, "mph", Mile::FACTOR / Hour::FACTOR;
}
impl Dimension for Length {
    type Base = Meter;
}
impl Dimension for Time {
    type Base = Second;
}
impl Dimension for Velocity {
    type Base = MetersPerSecond;
}

struct Quantity<U: Unit> {
    value: f64,
    unit: PhantomData<U>,
}

impl<U: Unit> Clone for Quantity<U> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<U: Unit> Copy for Quantity<U> {}

fn q<U: Unit>(value: f64) -> Quantity<U> {
    Quantity { value, unit: PhantomData }
}

impl<U: Unit> Quantity<U> {
    fn to<V: Unit<Dimension = U::Dimension>>(self) -> Quantity<V> {
        q(self.value * U::FACTOR / V::FACTOR)
    }
    fn base(self) -> Quantity<<U::Dimension as Dimension>::Base>
    where
        <U::Dimension as Dimension>::Base: Unit<Dimension = U::Dimension>,
    {
        self.to()
    }
}

impl<U: Unit, V: Unit<Dimension = U::Dimension>> Add<Quantity<V>> for Quantity<U> {
    type Output = Quantity<U>;
    fn add(self, o: Quantity<V>) -> Self {
        q(self.value + o.to::<U>().value)
    }
}
impl<U: Unit, V: Unit<Dimension = U::Dimension>> Sub<Quantity<V>> for Quantity<U> {
    type Output = Quantity<U>;
    fn sub(self, o: Quantity<V>) -> Self {
        q(self.value - o.to::<U>().value)
    }
}
impl<L, T> Div<Quantity<T>> for Quantity<L>
where
    L: Unit<Dimension = Length>,
    T: Unit<Dimension = Time>,
{
    type Output = Quantity<MetersPerSecond>;
    fn div(self, t: Quantity<T>) -> Self::Output {
        q(self.base().value / t.base().value)
    }
}
impl<U: Unit> Mul<Quantity<U>> for f64 {
    type Output = Quantity<U>;
    fn mul(self, x: Quantity<U>) -> Quantity<U> {
        q(self * x.value)
    }
}
impl<U: Unit, V: Unit<Dimension = U::Dimension>> PartialEq<Quantity<V>> for Quantity<U> {
    fn eq(&self, o: &Quantity<V>) -> bool {
        (self.value * U::FACTOR - o.value * V::FACTOR).abs() < 1e-9
    }
}
impl<U: Unit, V: Unit<Dimension = U::Dimension>> PartialOrd<Quantity<V>> for Quantity<U> {
    fn partial_cmp(&self, o: &Quantity<V>) -> Option<Ordering> {
        if self == o { Some(Ordering::Equal) } else { (self.value * U::FACTOR).partial_cmp(&(o.value * V::FACTOR)) }
    }
}
impl<U: Unit> Display for Quantity<U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.value, f)?;
        write!(f, " {}", U::SYMBOL)
    }
}
impl<U: Unit> LowerExp for Quantity<U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        LowerExp::fmt(&self.value, f)?;
        f.write_str(U::SYMBOL)
    }
}

// Typed ids into an arena.
struct Id<T>(u32, PhantomData<fn() -> T>);
impl<T> Copy for Id<T> {}
impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> PartialEq for Id<T> {
    fn eq(&self, o: &Self) -> bool {
        self.0 == o.0
    }
}
impl<T> Eq for Id<T> {}
impl<T> Hash for Id<T> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.0.hash(h)
    }
}
impl<T> Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.0)
    }
}

#[derive(Debug)]
struct Arena<T> {
    items: Vec<T>,
}
impl<T> Default for Arena<T> {
    fn default() -> Self {
        Arena { items: Vec::new() }
    }
}
impl<T> Arena<T> {
    fn alloc(&mut self, t: T) -> Id<T> {
        self.items.push(t);
        Id(self.items.len() as u32 - 1, PhantomData)
    }
    fn iter(&self) -> impl Iterator<Item = (Id<T>, &T)> {
        self.items.iter().enumerate().map(|(i, t)| (Id(i as u32, PhantomData), t))
    }
}
impl<T> std::ops::Index<Id<T>> for Arena<T> {
    type Output = T;
    fn index(&self, id: Id<T>) -> &T {
        &self.items[id.0 as usize]
    }
}
impl<T> std::ops::IndexMut<Id<T>> for Arena<T> {
    fn index_mut(&mut self, id: Id<T>) -> &mut T {
        &mut self.items[id.0 as usize]
    }
}

#[derive(Debug)]
struct City {
    name: &'static str,
    roads: Vec<Id<Road>>,
}
#[derive(Debug)]
struct Road {
    ends: [Id<City>; 2],
    length: f64,
}

fn main() {
    let marathon: Quantity<Kilometer> = q(42.195);
    println!("{marathon} = {:.3} = {:>12.1}", marathon.to::<Mile>(), marathon.base());
    let pace = marathon / q::<Hour>(2.0) ;
    println!("{pace:.4} {:.2}", pace.to::<Mph>());
    println!("{}", q::<Meter>(500.0) + q::<Kilometer>(1.5));
    println!("{:.3}", q::<Mile>(1.0) - q::<Meter>(609.344));
    println!("{} {}", q::<Hour>(1.0) == q::<Second>(3600.0), q::<Mile>(1.0) > q::<Kilometer>(2.0));
    println!("{:?} {:e}", q::<Hour>(f64::NAN).partial_cmp(&q::<Hour>(1.0)), 0.5 * marathon);
    println!("{} {}", <Length as Dimension>::Base::SYMBOL, size_of::<Quantity<Mile>>());

    let mut cities = Arena::<City>::default();
    let mut roads = Arena::<Road>::default();
    let [a, b, c] = ["Aix", "Brest", "Caen"].map(|name| cities.alloc(City { name, roads: vec![] }));
    for (x, y, length) in [(a, b, 1200.5), (b, c, 380.0), (c, a, 990.25)] {
        let r = roads.alloc(Road { ends: [x, y], length });
        cities[x].roads.push(r);
        cities[y].roads.push(r);
    }
    for (id, city) in cities.iter() {
        let total: f64 = city.roads.iter().map(|&r| roads[r].length).sum();
        let others: Vec<&str> = city
            .roads
            .iter()
            .flat_map(|&r| roads[r].ends)
            .filter(|&e| e != id)
            .map(|e| cities[e].name)
            .collect();
        println!("{id:?} {} {total} {others:?}", city.name);
    }
    println!("{:?}", cities[b]);
    println!("{:?}", roads.items.last());
}
