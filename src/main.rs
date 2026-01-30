use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_void};
use std::ptr;

// Minimal SPDK structures (opaque pointers)
#[repr(C)]
struct spdk_env_opts {
    name: *const c_char,
    core_mask: *const c_char,
    shm_id: c_int,
    mem_size: c_int,
    master_core: c_int,
    mem_channel: c_int,
    hugepage_single_segments: bool,
    unlink_hugepage: bool,
    hugedir: *const c_char,
    no_pci: bool,
}

// External SPDK functions
#[link(name = "spdk_env_dpdk")]
unsafe extern "C" {
    fn spdk_env_opts_init(opts: *mut spdk_env_opts);
    fn spdk_env_init(opts: *const spdk_env_opts) -> c_int;
}
fn main() {
    println!("SPDK Hello World!");
    
    unsafe {
        // Initialize SPDK environment options
        let mut opts: spdk_env_opts = std::mem::zeroed();
        spdk_env_opts_init(&mut opts);
        
        let name = CString::new("spdk_hello").unwrap();
        opts.name = name.as_ptr();
        opts.shm_id = -1;
        
        // Initialize SPDK environment
        println!("Initializing SPDK environment...");
        let rc = spdk_env_init(&opts);
        
        if rc == 0 {
            println!("✓ SPDK environment initialized successfully!");
        } else {
            eprintln!("✗ Failed to initialize SPDK (rc={})", rc);
            eprintln!("  Did you run 'sudo scripts/setup.sh' in SPDK directory?");
        }
    }
}