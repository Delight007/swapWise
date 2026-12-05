fn main() {
    // sqlx::migrate! embeds migration files at compile time. Cargo does not
    // track files outside the crate by default, so declare the canonical
    // migrations directory (supabase/migrations) as a rebuild trigger.
    println!("cargo:rerun-if-changed=../supabase/migrations");
    println!("cargo:rerun-if-changed=build.rs");
}
