//# dyn-clone = "1"
use dyn_clone::DynClone;
trait MyTrait: DynClone { fn recite(&self) -> String; }
impl MyTrait for String { fn recite(&self) -> String { format!("{self} ♫") } }
dyn_clone::clone_trait_object!(MyTrait);
#[derive(Clone)]
struct Container { x: Box<dyn MyTrait> }
fn main() {
    let line = "The slithy structs did gyre and gimble the namespace";
    let x: Box<dyn MyTrait> = Box::new(String::from(line));
    let c = Container { x: dyn_clone::clone_box(&*x) };
    println!("{} {}", x.recite(), c.clone().x.recite());
    println!("{:?}", dyn_clone::clone(&vec![1, 2]));
}
