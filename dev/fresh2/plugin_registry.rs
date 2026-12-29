//! A plugin host: factories registered by macro, capabilities discovered through Any, ordered shutdown.

use std::any::{type_name, Any, TypeId};
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::fmt::{self, Debug, Display};
use std::marker::PhantomData;
use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};

static LIVE: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u16, pub u16, pub u16);

impl Version {
    pub const fn compatible(self, need: Version) -> bool {
        self.0 == need.0 && (self.1 > need.1 || (self.1 == need.1 && self.2 >= need.2))
    }
}

impl Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Version(a, b, c) = self;
        write!(f, "v{a}.{b}.{c}")
    }
}

pub trait Plugin: Any + Send {
    fn name(&self) -> &str;
    fn version(&self) -> Version {
        Version(1, 0, 0)
    }
    fn requires(&self) -> &[(&'static str, Version)] {
        &[]
    }
    fn start(&mut self, ctx: &mut Context<'_>) -> Result<(), PluginError>;
    fn stop(&mut self) {}
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

#[derive(Debug)]
pub enum PluginError {
    Missing { plugin: String, dependency: String },
    Incompatible { dependency: String, found: Version, need: Version },
    Cycle(Vec<String>),
    Start(Cow<'static, str>),
    Panicked(String),
}

impl Display for PluginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing { plugin, dependency } => write!(f, "{plugin} needs {dependency}, which is not installed"),
            Self::Incompatible { dependency, found, need } => write!(f, "{dependency} is {found}, need {need}"),
            Self::Cycle(path) => write!(f, "dependency cycle: {}", path.join(" -> ")),
            Self::Start(why) => write!(f, "could not start: {why}"),
            Self::Panicked(why) => write!(f, "panicked: {why}"),
        }
    }
}

impl std::error::Error for PluginError {}

/// Typed services that plugins offer each other.
#[derive(Default, Clone)]
pub struct Services {
    map: Arc<RwLock<HashMap<TypeId, (Box<str>, Arc<dyn Any + Send + Sync>)>>>,
}

impl Services {
    pub fn provide<T: Any + Send + Sync>(&self, value: T) -> Option<Box<str>> {
        let short = type_name::<T>().rsplit("::").next().unwrap_or("?");
        self.map.write().unwrap().insert(TypeId::of::<T>(), (short.into(), Arc::new(value))).map(|old| old.0)
    }
    pub fn get<T: Any + Send + Sync>(&self) -> Option<Arc<T>> {
        let map = self.map.read().unwrap();
        let (_, any) = map.get(&TypeId::of::<T>())?;
        Arc::clone(any).downcast::<T>().ok()
    }
}

/// A key which remembers the type of its value.
pub struct Key<T>(&'static str, PhantomData<fn() -> T>);

impl<T> Key<T> {
    pub const fn new(name: &'static str) -> Self {
        Key(name, PhantomData)
    }
}

pub struct Context<'a> {
    services: &'a Services,
    settings: &'a BTreeMap<&'static str, Box<dyn Any + Send>>,
    log: &'a mut Vec<String>,
}

impl Context<'_> {
    fn setting<T: 'static + Clone>(&self, key: &Key<T>) -> Option<T> {
        self.settings.get(key.0)?.downcast_ref::<T>().cloned()
    }
    fn log(&mut self, args: fmt::Arguments<'_>) {
        self.log.push(args.to_string());
    }
}

macro_rules! plugin {
    (
        $ty:ident { $($field:ident : $fty:ty = $init:expr),* $(,)? }
        name $name:literal version $a:literal . $b:literal . $c:literal
        $(requires [$($dep:literal $da:literal . $db:literal . $dc:literal),+])?
        start |$self_:ident, $ctx:ident| $start:block
        $(stop |$stop_self:ident| $stop:block)?
    ) => {
        pub struct $ty { $($field: $fty),* }
        impl $ty {
            fn create() -> Box<dyn Plugin> {
                LIVE.fetch_add(1, Ordering::SeqCst);
                Box::new($ty { $($field: $init),* })
            }
        }
        impl Drop for $ty {
            fn drop(&mut self) { LIVE.fetch_sub(1, Ordering::SeqCst); }
        }
        impl Plugin for $ty {
            fn name(&self) -> &str { $name }
            fn version(&self) -> Version { Version($a, $b, $c) }
            $(fn requires(&self) -> &[(&'static str, Version)] { &[$(($dep, Version($da, $db, $dc))),+] })?
            fn start(&mut $self_, $ctx: &mut Context<'_>) -> Result<(), PluginError> $start
            $(fn stop(&mut $stop_self) $stop)?
            fn as_any_mut(&mut self) -> &mut dyn Any { self }
        }
    };
}

pub struct Clock(Box<dyn Fn() -> u64 + Send + Sync>);
#[derive(Debug, Default)]
pub struct Counters(Mutex<BTreeMap<String, u64>>);

const PREFIX: Key<String> = Key::new("prefix");
const LIMIT: Key<u32> = Key::new("limit");

plugin! {
    ClockPlugin { ticks: Arc<AtomicUsize> = Arc::default() }
    name "clock" version 2 . 1 . 0
    start |self, ctx| {
        let ticks = Arc::clone(&self.ticks);
        ctx.services.provide(Clock(Box::new(move || ticks.fetch_add(10, Ordering::Relaxed) as u64)));
        ctx.log(format_args!("clock ready"));
        Ok(())
    }
    stop |self| { println!("    clock ticked {}", self.ticks.load(Ordering::Relaxed)); }
}

plugin! {
    MetricsPlugin { started_at: Option<u64> = None }
    name "metrics" version 1 . 4 . 2
    requires ["clock" 2 . 0 . 5]
    start |self, ctx| {
        let clock = ctx.services.get::<Clock>().ok_or(PluginError::Start("no clock".into()))?;
        (clock.0)();
        self.started_at = Some((clock.0)());
        let replaced = ctx.services.provide(Counters::default());
        let limit = ctx.setting(&LIMIT);
        ctx.log(format_args!("metrics at {:?}, replaced {replaced:?}, limit {limit:?}", self.started_at));
        Ok(())
    }
    stop |self| { println!("    metrics ran since {}", self.started_at.take().unwrap()); }
}

plugin! {
    WebPlugin { hits: u32 = 0 }
    name "web" version 0 . 9 . 1
    requires ["metrics" 1 . 4 . 0, "clock" 2 . 1 . 0]
    start |self, ctx| {
        let prefix = ctx.setting(&PREFIX).unwrap_or_else(|| "/".to_owned());
        let counters = ctx.services.get::<Counters>().unwrap();
        for page in ["home", "about", "home"] {
            *counters.0.lock().unwrap().entry(format!("{prefix}{page}")).or_insert(0) += 1;
            self.hits += 1;
        }
        ctx.log(format_args!("web served {}", self.hits));
        Ok(())
    }
}

plugin! {
    Fragile { fuse: Vec<u8> = vec![1, 2, 3] }
    name "fragile" version 1 . 0 . 0
    start |self, _ctx| {
        let i = self.fuse.len();
        self.fuse[i] = 0;
        Ok(())
    }
}

plugin! { Picky {} name "picky" version 1 . 0 . 0 requires ["clock" 3 . 0 . 0] start |self, _ctx| { Ok(()) } }
plugin! { Lonely {} name "lonely" version 1 . 0 . 0 requires ["friend" 1 . 0 . 0] start |self, _ctx| { Ok(()) } }
plugin! { Chicken {} name "chicken" version 1 . 0 . 0 requires ["egg" 1 . 0 . 0] start |self, _ctx| { Ok(()) } }
plugin! { Egg {} name "egg" version 1 . 0 . 0 requires ["chicken" 1 . 0 . 0] start |self, _ctx| { Ok(()) } }

type Factory = fn() -> Box<dyn Plugin>;

#[derive(Default)]
struct Host {
    installed: Vec<Box<dyn Plugin>>,
    running: Vec<usize>,
    services: Services,
    settings: BTreeMap<&'static str, Box<dyn Any + Send>>,
    log: Vec<String>,
}

impl Host {
    fn install(&mut self, factories: &[Factory]) -> &mut Self {
        self.installed.extend(factories.iter().map(|f| f()));
        self
    }

    fn configure<T: Any + Send>(&mut self, key: Key<T>, value: T) {
        self.settings.insert(key.0, Box::new(value));
    }

    fn visit(&self, i: usize, path: &mut Vec<usize>, order: &mut Vec<usize>) -> Result<(), PluginError> {
        if order.contains(&i) {
            return Ok(());
        }
        if let Some(from) = path.iter().position(|&p| p == i) {
            let names = path[from..].iter().chain([&i]).map(|&p| self.installed[p].name().to_string());
            return Err(PluginError::Cycle(names.collect()));
        }
        path.push(i);
        let plugin = &self.installed[i];
        for &(dep, need) in plugin.requires() {
            let j = self.installed.iter().position(|p| p.name() == dep).ok_or_else(|| PluginError::Missing {
                plugin: plugin.name().to_string(),
                dependency: dep.to_string(),
            })?;
            let found = self.installed[j].version();
            if !found.compatible(need) {
                return Err(PluginError::Incompatible { dependency: dep.into(), found, need });
            }
            self.visit(j, path, order)?;
        }
        path.pop();
        order.push(i);
        Ok(())
    }

    fn start(&mut self) -> Result<Vec<String>, PluginError> {
        let mut order = Vec::new();
        for i in 0..self.installed.len() {
            self.visit(i, &mut Vec::new(), &mut order)?;
        }
        for i in order {
            let Host { installed, services, settings, log, running, .. } = self;
            let plugin = &mut installed[i];
            let mut ctx = Context { services, settings, log };
            let result = panic::catch_unwind(AssertUnwindSafe(|| plugin.start(&mut ctx)));
            result.unwrap_or_else(|payload| {
                let text = payload
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default();
                Err(PluginError::Panicked(text))
            })?;
            running.push(i);
        }
        Ok(self.running.iter().map(|&i| self.installed[i].name().to_uppercase()).collect())
    }

    fn find<T: Plugin>(&mut self) -> Option<&mut T> {
        self.installed.iter_mut().find_map(|p| p.as_any_mut().downcast_mut::<T>())
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        while let Some(i) = self.running.pop() {
            println!("  stopping {} {}", self.installed[i].name(), self.installed[i].version());
            self.installed[i].stop();
        }
    }
}

fn main() {
    panic::set_hook(Box::new(|info| {
        let at = info.location().map(|l| l.file().rsplit('/').next().unwrap_or("").len() > 0);
        println!("  [hook] a plugin panicked, location known: {at:?}");
    }));

    {
        let mut host = Host::default();
        host.install(&[WebPlugin::create, MetricsPlugin::create, ClockPlugin::create]);
        host.configure(PREFIX, "/site/".to_string());
        host.configure(LIMIT, 250);
        println!("started {:?}, {} live", host.start(), LIVE.load(Ordering::SeqCst));
        for line in &host.log {
            println!("  log: {line}");
        }
        println!("  {:?}", host.services.get::<Counters>());
        println!("  hits {:?}, fragile? {}", host.find::<WebPlugin>().map(|w| std::mem::replace(&mut w.hits, 0)), host.find::<Fragile>().is_some());
        println!("  hits {:?}", host.find::<WebPlugin>().map(|w| w.hits));
        println!("  names: {:?}", {
            let mut v: Vec<_> = host.services.map.read().unwrap().values().map(|(n, _)| n.clone()).collect();
            v.sort();
            v
        });
    }
    println!("{} live after shutdown", LIVE.load(Ordering::SeqCst));

    let sets: [&[Factory]; 4] = [
        &[ClockPlugin::create, Fragile::create, WebPlugin::create, MetricsPlugin::create],
        &[Picky::create, ClockPlugin::create],
        &[Lonely::create],
        &[ClockPlugin::create, Chicken::create, Egg::create],
    ];
    for set in sets {
        let mut host = Host::default();
        match host.install(set).start() {
            Ok(names) => println!("started {names:?}"),
            Err(e) => println!("failed: {e}"),
        }
    }
    println!("{} live at the end", LIVE.load(Ordering::SeqCst));
    println!("{}", type_name::<Version>().ends_with("Version"));
}
