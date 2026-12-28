//! What this phone can do: memory, free space, fast cores, engine build to use.
use std::path::Path;

#[cfg(target_vendor = "apple")]
fn sysctl(name: &str) -> Option<u64> {
    let n = std::ffi::CString::new(name).ok()?;
    let mut v = 0u64;
    let mut len = std::mem::size_of::<u64>();
    let rc = unsafe { libc::sysctlbyname(n.as_ptr(), &mut v as *mut _ as *mut _, &mut len, std::ptr::null_mut(), 0) };
    // 32-bit values land in the low half on little-endian Apple hardware
    (rc == 0 && v > 0).then_some(v)
}

pub fn ram_bytes() -> u64 {
    #[cfg(target_vendor = "apple")]
    return sysctl("hw.memsize").unwrap_or(4 << 30);
    #[cfg(not(target_vendor = "apple"))]
    unsafe {
        let pages = libc::sysconf(libc::_SC_PHYS_PAGES);
        let size = libc::sysconf(libc::_SC_PAGESIZE);
        if pages > 0 && size > 0 { pages as u64 * size as u64 } else { 4 << 30 }
    }
}

/// Memory as sold: the system reserves some, so an "8 GB" phone reports about 7.4.
pub fn ram_label_gb(bytes: u64) -> u64 {
    let gb = bytes as f64 / (1u64 << 30) as f64;
    [2, 3, 4, 6, 8, 12, 16, 24].into_iter().find(|&s| gb <= s as f64 * 1.01).unwrap_or(gb.round() as u64)
}

pub fn free_bytes(dir: &Path) -> u64 {
    let Ok(c) = std::ffi::CString::new(dir.to_string_lossy().as_bytes()) else { return 0 };
    unsafe {
        let mut s: libc::statvfs = std::mem::zeroed();
        if libc::statvfs(c.as_ptr(), &mut s) == 0 { s.f_bavail as u64 * s.f_frsize as u64 } else { 0 }
    }
}

/// Number of fast cores. Adding a phone's slow cores makes each step wait for them.
pub fn threads() -> i32 {
    #[cfg(target_vendor = "apple")]
    if let Some(n) = sysctl("hw.perflevel0.physicalcpu") {
        return (n as i32).clamp(2, 6);
    }
    let total = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let freqs: Vec<u64> = (0..64)
        .map_while(|i| std::fs::read_to_string(format!("/sys/devices/system/cpu/cpu{i}/cpufreq/cpuinfo_max_freq")).ok())
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    fast_cores(&freqs, total)
}

fn fast_cores(freqs: &[u64], total: usize) -> i32 {
    let slowest = freqs.iter().min().copied().unwrap_or(0);
    // Newer flagship chips have no small cores at all: their slowest runs well above 2.6 GHz.
    let all_big = slowest >= 2_600_000;
    let fast = freqs.iter().filter(|&&f| all_big || f > slowest).count();
    let n = if freqs.len() < total || fast == 0 { if total >= 8 { 4 } else { total } } else { fast };
    n.clamp(2, 6) as i32
}

/// Engine builds in order of preference for this processor.
pub fn engine_variants() -> &'static [&'static str] {
    #[cfg(all(target_arch = "aarch64", target_os = "android"))]
    {
        use std::arch::is_aarch64_feature_detected as has;
        if has!("dotprod") && has!("fp16") {
            return if has!("i8mm") { &["_v86", "_v82", "_v80"] } else { &["_v82", "_v80"] };
        }
        return &["_v80"];
    }
    #[allow(unreachable_code)]
    &[""]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn picks_fast_cores() {
        // 4 slow + 3 medium + 1 prime
        let khz = |v: &[u64]| v.iter().map(|m| m * 1000).collect::<Vec<_>>();
        assert_eq!(fast_cores(&khz(&[1800, 1800, 1800, 1800, 2400, 2400, 2400, 2840]), 8), 4);
        // 6 big + 2 prime, no small ones: leave two free for the rest of the phone
        assert_eq!(fast_cores(&khz(&[3530, 3530, 3530, 3530, 3530, 3530, 4320, 4320]), 8), 6);
        // every core equal, or frequencies hidden by the system
        assert_eq!(fast_cores(&[2000; 8], 8), 4);
        assert_eq!(fast_cores(&[], 8), 4);
        assert_eq!(fast_cores(&[], 4), 4);
    }
    #[test]
    fn labels_memory_as_sold() {
        assert_eq!(ram_label_gb((7.4 * (1u64 << 30) as f64) as u64), 8);
        assert_eq!(ram_label_gb((11.2 * (1u64 << 30) as f64) as u64), 12);
        assert_eq!(ram_label_gb((5.5 * (1u64 << 30) as f64) as u64), 6);
    }
}
