fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    u2015::run();
    u2015::raw::run();
    u2015::older::run();
    u2018::run();
    u2018::raw::run();
    u2018::older::run();
    u2021::run();
    u2021::raw::run();
    u2021::older::run();
    u2024::run();
    u2024::raw::run();
    u2024::older::run();
}
