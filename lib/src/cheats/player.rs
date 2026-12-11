#![allow(clippy::unreadable_literal)]

macro_rules! create_stat_module {
    ($name: ident, $loc: expr, $t: ty) => {
        pub mod $name {
            #![allow(dead_code)]
            use crate::error::Errno;
            use crate::memory;

            use libc::pid_t;

            pub const NAME: &str = stringify!($name);

            pub fn get(pid: pid_t) -> Result<$t, Errno> {
                memory::get_value_at_location(pid, $loc)
            }

            pub fn add(pid: pid_t, amount: $t) -> Result<$t, Errno> {
                memory::add_value_at_location(pid, $loc, amount)
            }

            pub fn set(pid: pid_t, amount: $t) -> Result<$t, Errno> {
                memory::set_value_at_location(pid, $loc, amount)?;
                Ok(amount)
            }

            pub fn sub(pid: pid_t, amount: $t) -> Result<$t, Errno> {
                memory::sub_value_at_location(pid, $loc, amount)
            }
        }
    };
}

create_stat_module!(health, 0x6c4b358, f32);
create_stat_module!(armor, 0x6c4b358 + 0x8, f32);
create_stat_module!(money, 0xb7ce50, i32);
create_stat_module!(money_anim, 0xb7ce54, i32);

pub mod infinite_ammo {
    use libc::pid_t;
    use crate::memory;

    const LOC_TOTAL: u64 = 0x007428e6;
    const LOC_MAG: u64 = 0x007428b0;
    const INST_TOTAL: [u8;3] = [ 0xff, 0x4e, 0xc ];
    const INST_MAG: [u8;3] = [ 0x89, 0x46, 0x8 ];

    pub const NAME: &str = "Infinite Ammo";

    pub fn enable(pid: pid_t) -> std::io::Result<bool> {
        if !is_enabled(pid)? {
            memory::fill_bytes(pid, LOC_TOTAL, 0x90, INST_TOTAL.len())?;
            memory::fill_bytes(pid, LOC_MAG, 0x90, INST_MAG.len())?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn disable(pid: pid_t) -> std::io::Result<bool> {
        if is_enabled(pid)? {
            memory::write_bytes(pid, LOC_TOTAL, &INST_TOTAL)?;
            memory::write_bytes(pid, LOC_MAG, &INST_MAG)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn is_enabled(pid: pid_t) -> std::io::Result<bool> {
        Ok(!memory::is_value_at_equal(pid, LOC_TOTAL, &INST_TOTAL)? && !memory::is_value_at_equal(pid, LOC_MAG, &INST_MAG)?)
    }
}

pub mod duplicate_ammo {
    use iced_x86::code_asm::*;
    use libc::pid_t;
    use crate::{error::Result, memory, util};

    const LOC_CAVE: u64 = 0x12FAC31;
    const LOC_JMP_TO_CAVE: u64 = 0x007428af;
    const ORIGINAL_CODE: [u8;7] = [ 0x48, 0x89, 0x46, 0x08, 0x8B, 0x46, 0x0C ];
    const AOB: [u8;9] = [ 0x48, 0x89, 0x46, 0x08, 0x8b, 0x46, 0x0c, 0x85, 0xc0 ];

    pub const NAME: &str = "Duplicate Ammo";

    pub fn enable(pid: pid_t) -> Result<bool> {
        if !is_enabled(pid)? {
            let mut asm = CodeAssembler::new(32).unwrap();
            asm.mov(ebx,LOC_CAVE as u32)?;
            asm.jmp(ebx)?;
            let jmp_to_cave_bytes = asm.assemble(LOC_JMP_TO_CAVE)?;
            memory::write_bytes(pid, LOC_JMP_TO_CAVE, &jmp_to_cave_bytes)?;

            // No need to rewrite the cave if it already exists :p
            if memory::is_value_at_equal(pid, LOC_CAVE, &[0])? {
                asm.reset();
                asm.mov(ebx, 0x2)?;
                asm.mul(ebx)?;
                asm.mov(dword_ptr(esi + 8), eax)?;
                asm.mov(eax, dword_ptr(esi + 0xc))?;
                asm.mov(ebx, LOC_JMP_TO_CAVE as u32 + jmp_to_cave_bytes.len() as u32)?;
                asm.jmp(ebx)?;
                let cave_bytes = asm.assemble(LOC_CAVE)?;
                memory::write_bytes(pid, LOC_CAVE, &cave_bytes)?;
            }
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn disable(pid: pid_t) -> Result<bool> {
        if is_enabled(pid)? {
            memory::write_bytes(pid, LOC_JMP_TO_CAVE, &ORIGINAL_CODE)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn is_enabled(pid: pid_t) -> Result<bool> {
        Ok(!memory::is_value_at_equal(pid, LOC_JMP_TO_CAVE, &ORIGINAL_CODE)?)
    }

    pub fn try_find_aob(pid: pid_t) -> Result<Vec<u64>> {
        let maps = util::get_mem_maps(pid)?;
        let mut finds = Vec::new();

        let bytes_present = {
            let mut bytes_present = [false;256];
            for byte in AOB {
                bytes_present[byte as usize] = true;
            }
            bytes_present
        };

        let offsets: [Vec<usize>; 256] = {
            let mut offsets = [const { Vec::new() }; 256];
            for (idx, &byte) in AOB.iter().enumerate() {
                offsets[byte as usize].push(idx);
            }
            offsets
        };

        for map in maps.iter().filter(|map| map.perms.x
        && !map.pathname.contains("wine")
        && !map.pathname.contains(".dll")
        && !map.pathname.contains(".so")
        && !map.pathname.contains(".drv")
        && !map.pathname.contains("(deleted)")) {
            println!("Scanning map [{:#X}-{:#X}]({} B) {}", map.start, map.end, map.size, map.pathname);
            let data = memory::read_bytes(pid, map.start, map.size)?;

            // Doing it like grep!
            let last_aob_idx = AOB.len() - 1;

            'main: for idx in (last_aob_idx..map.size).step_by(AOB.len()) {
                let byte = data[idx];
                if !bytes_present[byte as usize] { continue; }                

                let mut found = None;
                for &offset in &offsets[byte as usize] {
                    if byte == AOB[offset] {
                        found = Some(offset);
                        break;
                    }
                }


                if let Some(matched_idx) = found  {
                    let slice_start = idx - matched_idx;
                    if data[slice_start + last_aob_idx] != AOB[last_aob_idx] { continue; }

                    for idx in 0..matched_idx {
                        if data[slice_start + idx] != AOB[idx] { continue 'main; }
                    }
    
                    for idx in (matched_idx + 1)..last_aob_idx {
                        if data[slice_start + idx] != AOB[idx] { continue 'main; }
                    }
    
                    let real_addr = slice_start as u64 + map.start;
                    println!("Found match at address {real_addr:#X}!");
                    finds.push(real_addr);
                } else {
                    continue;
                };
            }
        }

        Ok(finds)
    }
}

