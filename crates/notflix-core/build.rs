fn main() {
    // sqlx::migrate! embeds these at compile time; rebuild when one is added.
    println!("cargo:rerun-if-changed=migrations");
}
