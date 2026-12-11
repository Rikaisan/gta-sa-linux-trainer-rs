use std::collections::HashMap;
use libc::pid_t;
use sysinfo::System;

use crate::error::Result;
use crate::memory::{self, get_mem_maps};

/// # Panics
/// When sysinfo is unable to start
#[must_use]
pub fn get_gta_sa_pid() -> Option<u32> {
    let mut system = System::new().expect("Couldn't initialize sysinfo");
    system.refresh_all();

    let matching: HashMap<&str, u32> = system
        .processes()
        .iter()
        .filter(|&(_, proc)| proc.name().eq("gta-sa.exe") || proc.name().eq("gta_sa.exe"))
        .map(|(pid, proc)| {
            let pid = pid.as_u32();
            (
                proc.name()
                    .to_str()
                    .unwrap_or_else(|| panic!("Invalid process name on process with id {pid}")),
                pid,
            )
        })
        .collect();
    match matching.len() {
        0 => None,
        1 => Some(*matching.iter().next()?.1),
        2.. => Some(*matching.get("gta_sa.exe")?), // Preffer original process instead of the Steam launcher
    }
}

pub fn get_mem_base(pid: pid_t) -> Result<u64> {
    let maps = get_mem_maps(pid)?;
    for map in maps {
        if map.pathname.ends_with("gta-sa.exe") {
            return Ok(map.start);
        }
    }
    unreachable!()
}

// Algorithm based on the fast string search that grep uses!
// TODO: Add support for unknown/wildcard bytes
pub fn try_find_aob(pid: pid_t, aob: &[u8]) -> Result<Vec<u64>> {
    let maps = memory::get_mem_maps(pid)?;
    let mut finds = Vec::new();

    let bytes_present = {
        let mut bytes_present = [false;256];
        for &byte in aob {
            bytes_present[byte as usize] = true;
        }
        bytes_present
    };

    let offsets: [Vec<usize>; 256] = {
        let mut offsets = [const { Vec::new() }; 256];
        for (idx, &byte) in aob.iter().enumerate() {
            offsets[byte as usize].push(idx);
        }
        offsets
    };

    for map in maps.iter()
    .filter(|map| map.perms.x
        && !map.pathname.contains("wine")
        && !map.pathname.contains(".dll")
        && !map.pathname.contains(".so")
        && !map.pathname.contains(".drv")
        && !map.pathname.contains("(deleted)")
    ) {
        // println!("Scanning map [{:#X}-{:#X}]({} B) {}", map.start, map.end, map.size, map.pathname);
        let data = memory::read_bytes(pid, map.start, map.size)?;

        let last_aob_idx = aob.len() - 1;
        
        'main: for idx in (last_aob_idx..map.size).step_by(aob.len()) {
            let byte = data[idx];
            if !bytes_present[byte as usize] { continue; }                

            let mut found = None;
            for &offset in &offsets[byte as usize] {
                if byte == aob[offset] {
                    found = Some(offset);
                    break;
                }
            }

            if let Some(matched_idx) = found  {
                let slice_start = idx - matched_idx;
                if data[slice_start + last_aob_idx] != aob[last_aob_idx] { continue; }

                for idx in 0..matched_idx {
                    if data[slice_start + idx] != aob[idx] { continue 'main; }
                }

                // Skip matched idx as we already tested it :p

                for idx in (matched_idx + 1)..last_aob_idx {
                    if data[slice_start + idx] != aob[idx] { continue 'main; }
                }

                let real_addr = slice_start as u64 + map.start;
                finds.push(real_addr);
            } else {
                continue;
            };
        }
    }

    Ok(finds)
}