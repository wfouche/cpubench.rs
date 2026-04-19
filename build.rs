// build.rs
fn main() {
    cc::Build::new()
        .file("countdown.c")
        .flag("-std=c99")
        .opt_level(3)
        .compile("countdown");
}