fn main() {
    // sqlx embeds the migrations at compile time, but Cargo does not watch them by itself.
    println!("cargo:rerun-if-changed=migrations");
}
