//! A game scene stored as RON: enums, tuples, maps, comments and pretty printing.
use ron::ser::{to_string_pretty, PrettyConfig};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Scene {
    name: String,
    gravity: f32,
    #[serde(default)]
    ambient: Option<Color>,
    materials: BTreeMap<String, Material>,
    entities: Vec<Entity>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Color(u8, u8, u8);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
enum Material {
    Glass,
    Metal { reflectivity: f64 },
    Textured(String, (u32, u32)),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Entity {
    id: u32,
    symbol: char,
    position: [f32; 3],
    #[serde(default)]
    parent: Option<u32>,
    #[serde(default)]
    components: Vec<Component>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
enum Component {
    Health(i32),
    Tag(Marker),
    Script { path: String, args: Vec<String> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Marker;

const SCENE: &str = r##"
#![enable(implicit_some)]
// A scene may contain comments
Scene(
    name: "Level \"1\"",
    gravity: -9.81,
    ambient: (32, 0x20, 0b100000), /* block /* nested */ comment */
    materials: {
        "window": Glass,
        "sword": Metal(reflectivity: 0.9),
        "floor": Textured(r#"C:\tex\"floor".png"#, (512, 256)),
    },
    entities: [
        (id: 1, symbol: '@', position: (0.0, 1, -2.5), components: [Health(100), Tag(Marker)]),
        (id: 2, symbol: '\'', position: (1e3, 0.5, 0.0), parent: 1,
         components: [Script(path: "ai.lua", args: ["fast", "x\ty"])]),
    ],
)
"##;

fn main() {
    let mut scene: Scene = ron::from_str(SCENE).expect("scene parses");
    println!("{scene:#?}");
    println!("{}", ron::to_string(&scene).unwrap());

    scene.entities.retain(|e| e.parent.is_none());
    scene.materials.remove("floor");
    println!("{}", to_string_pretty(&scene, PrettyConfig::default()).unwrap());

    let config = PrettyConfig::new()
        .depth_limit(2)
        .indentor("  ")
        .struct_names(true)
        .separate_tuple_members(true)
        .enumerate_arrays(true);
    let text = to_string_pretty(&scene, config).unwrap();
    println!("{text}");
    let back: Scene = ron::from_str(&text).unwrap();
    println!("round trip: {}", back == scene);

    let total: i32 = scene
        .entities
        .iter()
        .flat_map(|e| &e.components)
        .filter_map(|c| if let Component::Health(h) = c { Some(h) } else { None })
        .sum();
    println!("total health {total}");
    println!("{:?}", ron::from_str::<Vec<Option<Color>>>("[Some((1,2,3)), None]"));
    println!("{:?}", ron::from_str::<(Marker, (), bool, i8)>("(Marker, (), true, -5)"));
}
