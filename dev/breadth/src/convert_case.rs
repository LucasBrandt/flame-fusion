//# convert_case = "0.12"
use convert_case::{Boundary, Case, Casing, Converter};
fn main() {
    println!("{} {}", "My variable NAME".to_case(Case::Snake), "ronnie_james_dio".to_case(Case::Constant));
    println!("{} {}", "XMLHttpRequest2".to_case(Case::Kebab), "snake_case".from_case(Case::Snake).to_case(Case::Title));
    println!("{} {}", "aBc".to_case(Case::Camel), "2020-04-16_my_cat".from_case(Case::Kebab).to_case(Case::Pascal));
    println!("{}", Converter::new().set_boundaries(&[Boundary::Underscore]).to_case(Case::Upper).convert("a_b-c"));
}
