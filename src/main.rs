mod config;
mod providers;

fn main() {
    println!("🚀 Kube LifeLine (kll) v{}", env!("CARGO_PKG_VERSION"));

    let clusters = config::Config::load("kll.toml");
    match clusters {
        Ok(clusters) => {
            println!("Loaded clusters: {:?}", clusters);
        },
        Err(e) => {
            println!("Error loading config: {}", e);
        }
    }
}
