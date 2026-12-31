// refused: depends on internals of rustc that Flame Fusion does not model
async fn wait(n: u64) -> u64 {
    let list = [n; 4];
    std::future::ready(()).await;
    list[1]
}

fn main() {
    println!("{}", std::mem::size_of_val(&wait(1)));
}
