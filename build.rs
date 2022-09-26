fn main() {
    println!(
        "cargo:rustc-env=RAUP_TARGET={}",
        std::env::var("TARGET").unwrap()
    );
}
