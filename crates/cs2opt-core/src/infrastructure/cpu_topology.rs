//! Physical core / P-core / E-core detection via
//! `GetLogicalProcessorInformationEx(RelationProcessorCore)`.
//! `EfficiencyClass` is higher for performance cores on hybrid CPUs (Intel 12th gen+).

use crate::domain::CpuCore;

/// Parse a raw SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX buffer (RelationProcessorCore).
/// Layout (x64): Relationship u32 @0, Size u32 @4, PROCESSOR_RELATIONSHIP @8:
///   Flags u8 @8, EfficiencyClass u8 @9, Reserved[20], GroupCount u16 @30,
///   GROUP_AFFINITY[GroupCount] @32 { Mask usize @+0, Group u16 @+8, Reserved[3] } (16 bytes each)
pub fn parse_core_buffer(buf: &[u8]) -> Vec<CpuCore> {
    const RELATION_PROCESSOR_CORE: u32 = 0;
    let rd_u32 = |o: usize| u32::from_le_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]);
    let rd_u16 = |o: usize| u16::from_le_bytes([buf[o], buf[o + 1]]);
    let rd_u64 = |o: usize| {
        let mut b = [0u8; 8];
        b.copy_from_slice(&buf[o..o + 8]);
        u64::from_le_bytes(b)
    };

    let mut cores = Vec::new();
    let mut off = 0usize;
    while off + 48 <= buf.len() {
        let rel = rd_u32(off);
        let size = rd_u32(off + 4) as usize;
        if size == 0 || off + size > buf.len() {
            break;
        }
        if rel == RELATION_PROCESSOR_CORE {
            let eff = buf[off + 9];
            let groups = rd_u16(off + 30) as usize;
            let mut lps = Vec::new();
            for g in 0..groups.max(1) {
                let ga = off + 32 + g * 16;
                if ga + 16 > off + size {
                    break;
                }
                let mask = rd_u64(ga);
                let group = rd_u16(ga + 8) as u32;
                for bit in 0..64u32 {
                    if mask & (1u64 << bit) != 0 {
                        lps.push(group * 64 + bit);
                    }
                }
            }
            cores.push(CpuCore {
                index: cores.len() as u32,
                efficiency_class: eff,
                is_performance: false,
                logical_processors: lps,
            });
        }
        off += size;
    }
    // On hybrid CPUs the highest efficiency class = P-cores. Non-hybrid: all "P".
    let max_eff = cores.iter().map(|c| c.efficiency_class).max().unwrap_or(0);
    for c in &mut cores {
        c.is_performance = c.efficiency_class == max_eff;
    }
    cores
}

#[cfg(windows)]
pub fn read_cores() -> Option<Vec<CpuCore>> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLogicalProcessorInformationEx(relationship: i32, buffer: *mut u8, returned_length: *mut u32) -> i32;
    }
    unsafe {
        let mut len = 0u32;
        GetLogicalProcessorInformationEx(0, std::ptr::null_mut(), &mut len);
        if len == 0 {
            return None;
        }
        // u64-aligned buffer
        let mut storage = vec![0u64; (len as usize).div_ceil(8)];
        let ptr = storage.as_mut_ptr() as *mut u8;
        if GetLogicalProcessorInformationEx(0, ptr, &mut len) == 0 {
            return None;
        }
        let buf = std::slice::from_raw_parts(ptr, len as usize);
        let cores = parse_core_buffer(buf);
        (!cores.is_empty()).then_some(cores)
    }
}

#[cfg(not(windows))]
pub fn read_cores() -> Option<Vec<CpuCore>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(eff: u8, mask: u64) -> Vec<u8> {
        let mut r = vec![0u8; 48];
        r[0..4].copy_from_slice(&0u32.to_le_bytes());
        r[4..8].copy_from_slice(&48u32.to_le_bytes());
        r[9] = eff;
        r[30..32].copy_from_slice(&1u16.to_le_bytes());
        r[32..40].copy_from_slice(&mask.to_le_bytes());
        r
    }

    #[test]
    fn hybrid_parse() {
        // 2 P-cores with SMT (LP 0-1, 2-3) + 2 E-cores (LP 4, 5)
        let mut buf = Vec::new();
        buf.extend(record(1, 0b11));
        buf.extend(record(1, 0b1100));
        buf.extend(record(0, 0b10000));
        buf.extend(record(0, 0b100000));
        let cores = parse_core_buffer(&buf);
        assert_eq!(cores.len(), 4);
        assert!(cores[0].is_performance && cores[1].is_performance);
        assert!(!cores[2].is_performance);
        assert_eq!(cores[1].logical_processors, vec![2, 3]);
        assert_eq!(cores[3].logical_processors, vec![5]);
    }
}
