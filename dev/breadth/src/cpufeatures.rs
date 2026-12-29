//# cpufeatures = "0.3"
cpufeatures::new!(cpuid_aes, "aes");
fn main() {
    let token: cpuid_aes::InitToken = cpuid_aes::init();
    println!("{}", token.get() == cpuid_aes::get());
}
