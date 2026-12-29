use std::hint::black_box;
use std::mem::size_of;
use std::time::Instant;

#[repr(C)]
struct MemoryStatusEx {
    dw_length: u32,
    dw_memory_load: u32,
    ull_total_phys: u64,
    ull_avail_phys: u64,
    ull_total_page_file: u64,
    ull_avail_page_file: u64,
    ull_total_virtual: u64,
    ull_avail_virtual: u64,
    ull_avail_extended_virtual: u64,
}

#[link(name = "kernel32")]
extern "system" {
    fn GlobalMemoryStatusEx(lp_buffer: *mut MemoryStatusEx) -> i32;
    fn GetDiskFreeSpaceExW(
        lp_directory_name: *const u16,
        lp_free_bytes_available_to_caller: *mut u64,
        lp_total_number_of_bytes: *mut u64,
        lp_total_number_of_free_bytes: *mut u64,
    ) -> i32;
    fn GetTickCount64() -> u64;
}

fn main() {
    let start_total = Instant::now();

    println!("==============================================================");
    println!("  🦀 RUST TURBO MONITOR v0.1 — Native Zero-Overhead Edition");
    println!("==============================================================");

    // 1. Live Win32 Kernel Memory Query (Zero Garbage Collector, Zero Runtime Bloat)
    unsafe {
        let mut mem = MemoryStatusEx {
            dw_length: size_of::<MemoryStatusEx>() as u32,
            dw_memory_load: 0,
            ull_total_phys: 0,
            ull_avail_phys: 0,
            ull_total_page_file: 0,
            ull_avail_page_file: 0,
            ull_total_virtual: 0,
            ull_avail_virtual: 0,
            ull_avail_extended_virtual: 0,
        };
        if GlobalMemoryStatusEx(&mut mem) != 0 {
            let total_gb = mem.ull_total_phys as f64 / 1_073_741_824.0;
            let free_gb = mem.ull_avail_phys as f64 / 1_073_741_824.0;
            let used_gb = total_gb - free_gb;
            println!(
                "  [RAM]  Terpakai : {:.2} GB / {:.2} GB ({}%) | Tersedia: {:.2} GB",
                used_gb, total_gb, mem.dw_memory_load, free_gb
            );
        }

        // 2. Live NVMe SSD C:\ Capacity Query
        let c_drive: [u16; 4] = [b'C' as u16, b':' as u16, b'\\' as u16, 0];
        let mut free_avail = 0u64;
        let mut total_bytes = 0u64;
        let mut total_free = 0u64;
        if GetDiskFreeSpaceExW(
            c_drive.as_ptr(),
            &mut free_avail,
            &mut total_bytes,
            &mut total_free,
        ) != 0
        {
            let total_ssd = total_bytes as f64 / 1_073_741_824.0;
            let free_ssd = total_free as f64 / 1_073_741_824.0;
            println!(
                "  [SSD]  Drive C: : {:.2} GB Kosong dari {:.2} GB Total",
                free_ssd, total_ssd
            );
        }

        // 3. System Uptime
        let uptime_mins = (GetTickCount64() / 1000) / 60;
        println!("  [OS]   Uptime   : {} menit sejak booting terakhir", uptime_mins);
    }

    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    println!("  [CPU]  Logical Cores Terdeteksi (Intel i3-N305): {} Threads", threads);

    // 4. Pure Rust Speed Demo: 50,000,000 cryptographic hash-mix operations
    let bench_start = Instant::now();
    let mut acc: u64 = 0x9E37_79B9_7F4A_7C15;
    for i in 0..50_000_000u64 {
        acc = black_box(acc.wrapping_mul(6364136223846793005).wrapping_add(i ^ (acc >> 29)));
    }
    let bench_elapsed = bench_start.elapsed();

    println!("--------------------------------------------------------------");
    println!(
        "  ⚡ Benchmark Rust: 50.000.000 operasi selesai dalam {:.2?}!",
        bench_elapsed
    );
    println!("  🔒 Checksum Aman : 0x{:016X} (Memory-Safe, 0 MB GC)", acc);
    println!(
        "  🚀 Total Waktu Eksekusi Program: {:.2?}",
        start_total.elapsed()
    );
    println!("==============================================================");
}
