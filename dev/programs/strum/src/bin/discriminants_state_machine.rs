//! EnumDiscriminants, EnumIs, EnumTryAs and EnumTable-like lookups in a state machine.
use std::collections::BTreeMap;
use strum::{AsRefStr, Display, EnumDiscriminants, EnumIs, EnumIter, EnumString, EnumTryAs, IntoDiscriminant};
use strum::{IntoEnumIterator, IntoStaticStr};

#[derive(Debug, Clone, EnumDiscriminants, EnumIs, EnumTryAs)]
#[strum_discriminants(name(StateKind), vis(pub))]
#[strum_discriminants(derive(EnumIter, EnumString, Display, IntoStaticStr, Hash, PartialOrd, Ord))]
#[strum_discriminants(strum(serialize_all = "snake_case"))]
enum State {
    Idle,
    Connecting { host: String, attempt: u32 },
    Connected(Session),
    #[strum_discriminants(strum(serialize = "failed", to_string = "FAILED"))]
    GaveUp(String, u32),
}

#[derive(Debug, Clone, PartialEq)]
struct Session {
    id: u64,
    bytes: usize,
}

#[derive(Debug, Clone, AsRefStr, IntoStaticStr)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
enum Event<'a> {
    Dial(&'a str),
    Accepted { id: u64 },
    #[strum(serialize = "DATA")]
    Received(&'a [u8]),
    TimedOut,
}

impl State {
    fn on(self, event: &Event) -> Result<State, (StateKind, &'static str)> {
        let kind = StateKind::from(&self);
        Ok(match (self, event) {
            (State::Idle, Event::Dial(host)) => State::Connecting { host: host.to_string(), attempt: 1 },
            (State::Connecting { .. }, Event::Accepted { id }) => State::Connected(Session { id: *id, bytes: 0 }),
            (State::Connecting { host, attempt }, Event::TimedOut) if attempt < 3 => {
                State::Connecting { host, attempt: attempt + 1 }
            }
            (State::Connecting { host, attempt }, Event::TimedOut) => State::GaveUp(host, attempt),
            (State::Connected(s), Event::Received(data)) => {
                State::Connected(Session { bytes: s.bytes + data.len(), ..s })
            }
            (State::Connected(_), Event::TimedOut) => State::Idle,
            (_, event) => return Err((kind, event.into())),
        })
    }
}

fn run(events: &[Event], visits: &mut BTreeMap<StateKind, u32>) -> Result<State, (StateKind, &'static str)> {
    let mut state = State::Idle;
    for event in events {
        let before = state.discriminant();
        state = state.on(event)?;
        let after: StateKind = (&state).into();
        println!("{before:>10} --{:-<10}> {after}", event.as_ref());
        *visits.entry(after).or_default() += 1;
    }
    Ok(state)
}

fn main() {
    let mut visits = BTreeMap::new();
    let dial = Event::Dial("example.org");
    let good = [dial.clone(), Event::TimedOut, Event::Accepted { id: 77 }, Event::Received(b"hello"), Event::Received(b"!")];
    let state = run(&good, &mut visits).unwrap();
    println!("{state:?}");
    println!("idle={} connected={} gave_up={}", state.is_idle(), state.is_connected(), state.is_gave_up());
    println!("{:?} {:?}", state.try_as_connected_ref().map(|s| s.bytes), state.clone().try_as_gave_up());
    let mut state = state;
    if let Some(session) = state.try_as_connected_mut() {
        session.id += 1;
    }
    println!("{:?}", state.try_as_connected());

    let state = run(&[dial, Event::TimedOut, Event::TimedOut, Event::TimedOut], &mut visits).unwrap();
    if let Some((host, attempts)) = state.try_as_gave_up_ref() {
        println!("{host} unreachable after {attempts}");
    }

    for kind in StateKind::iter() {
        let name: &'static str = kind.into();
        println!("{kind:?} {kind} {name} visits={}", visits.get(&kind).copied().unwrap_or(0));
    }
    println!("{:?} {:?}", "connected".parse::<StateKind>(), "failed".parse::<StateKind>());
    println!("{:?}", "GaveUp".parse::<StateKind>().map_err(|e| e.to_string()));
    println!("{}", StateKind::Idle < StateKind::GaveUp && StateKind::Connected as usize == 2);

    match run(&[Event::Dial("h"), Event::Received(&[0; 4])], &mut visits) {
        Ok(state) => println!("ended in {state:?}"),
        Err((kind, event)) => {
            println!("illegal event {event} in state {kind}");
            std::process::exit(40 + kind as i32);
        }
    }
}
