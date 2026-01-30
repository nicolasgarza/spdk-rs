fn main() {
	let spdk_dir = std::env::var("SPDK_DIR")
        .unwrap_or_else(|_| format!("{}/spdk", std::env::var("HOME").unwrap()));
    
    println!("cargo:rustc-link-search={}/build/lib", spdk_dir);
    println!("cargo:rustc-link-lib=spdk_env_dpdk");
    println!("cargo:rustc-link-lib=spdk_log");
    println!("cargo:rustc-link-lib=spdk_util");
    println!("cargo:rustc-link-lib=rte_eal");
}