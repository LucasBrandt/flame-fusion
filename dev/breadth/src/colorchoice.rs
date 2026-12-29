//# colorchoice = "1"
use colorchoice::ColorChoice;
fn main() {
    println!("{:?}", ColorChoice::global());
    ColorChoice::Always.write_global();
    println!("{:?} {:?}", ColorChoice::global(), ColorChoice::default());
}
