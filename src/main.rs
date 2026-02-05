fn main() {
    println!("🚀 Kube LifeLine (kll) v{}", env!("CARGO_PKG_VERSION"));
    println!("   Disaster Recovery for Kubernetes clusters");
    println!();
    println!("   Usage: kll [COMMAND]");
    println!();
    println!("   Available commands:");
    println!("     start   - Start SSH tunnel and spawn rescue shell");
    println!("     status  - Check tunnel status");
    println!("     stop    - Stop active tunnel");
    println!();
    println!("🔧 This is a development version. Stay tuned!");
}
