//! Picks the newest version that satisfies every requirement.
use semver::{BuildMetadata, Prerelease, Version, VersionReq};
use std::collections::BTreeMap;

fn best<'a>(versions: &'a [Version], reqs: &[VersionReq]) -> Option<&'a Version> {
    versions.iter().filter(|v| reqs.iter().all(|r| r.matches(v))).max()
}

fn main() {
    let index: BTreeMap<&str, Vec<Version>> = [
        ("json", vec!["0.9.1", "1.0.0-rc.1", "1.0.0", "1.2.3", "2.0.0"]),
        ("http", vec!["0.1.0", "0.1.7", "0.2.0", "0.2.12"]),
    ]
    .into_iter()
    .map(|(n, vs)| (n, vs.into_iter().map(|v| Version::parse(v).unwrap()).collect()))
    .collect();
    for (name, wants) in [
        ("json", vec!["^1", ">=1.0, <1.2"]),
        ("json", vec!["~1.2.1"]),
        ("json", vec![">=1.0.0-rc.1, <1.0.0"]),
        ("http", vec!["0.1"]),
        ("http", vec!["0.2.*", "!=1"]),
        ("http", vec!["^0.3"]),
    ] {
        let reqs: Result<Vec<_>, _> = wants.iter().map(|w| VersionReq::parse(w)).collect();
        match reqs {
            Ok(reqs) => println!("{name} {wants:?} -> {}", best(&index[name], &reqs).map_or("nothing".to_string(), |v| v.to_string())),
            Err(e) => println!("{name} {wants:?}: {e}"),
        }
    }
    let mut v = Version::new(1, 4, 9);
    v.pre = Prerelease::new("beta.2").unwrap();
    v.build = BuildMetadata::new("g1234").unwrap();
    println!("{v} {:?} {}", v, v < Version::new(1, 4, 9));
    v.minor += 1;
    println!("{}", v);
    for bad in ["1.2", "1.02.3", "a.b.c", "1.2.3-", "99999999999999999999.0.0"] {
        println!("{bad:?}: {}", Version::parse(bad).unwrap_err());
    }
    let mut list: Vec<Version> = ["1.0.0", "1.0.0-alpha.10", "1.0.0-alpha.2", "1.0.0-alpha.beta", "0.9.0"].iter().map(|s| s.parse().unwrap()).collect();
    list.sort();
    println!("{}", list.iter().map(ToString::to_string).collect::<Vec<_>>().join(" < "));
}
