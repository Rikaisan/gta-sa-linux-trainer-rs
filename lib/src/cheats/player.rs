#![allow(clippy::unreadable_literal)]

use libc::pid_t;

use crate::{error::Error, memory, util};

const PLAYER_POINTER_OFFSET_FROM_BASE: u64 = 0x0077cd98;

fn get_player_base(pid: pid_t) -> Result<u64, Error> {
    let base = util::get_mem_base(pid)?;
    Ok(memory::get_value_at_location::<u32>(pid, base + PLAYER_POINTER_OFFSET_FROM_BASE)? as u64) // the game is 32 bits, so the player pointer is a u32
}

// For values stored in a static address
macro_rules! create_stat_module_from_static_offset {
    ($name: ident, $loc: expr, $t: ty) => {
        pub mod $name {
            #![allow(dead_code)]
            use crate::error::Error;
            use crate::memory;
            use crate::util;

            use libc::pid_t;

            pub const NAME: &str = stringify!($name);

            pub fn get(pid: pid_t) -> Result<$t, Error> {
                Ok(memory::get_value_at_location(pid, util::get_mem_base(pid)? + $loc)?)
            }

            pub fn add(pid: pid_t, amount: $t) -> Result<$t, Error> {
                Ok(memory::add_value_at_location(pid, util::get_mem_base(pid)? + $loc, amount)?)
            }

            pub fn set(pid: pid_t, amount: $t) -> Result<$t, Error> {
                memory::set_value_at_location(pid, util::get_mem_base(pid)? + $loc, amount)?;
                Ok(amount)
            }

            pub fn sub(pid: pid_t, amount: $t) -> Result<$t, Error> {
                Ok(memory::sub_value_at_location(pid, util::get_mem_base(pid)? + $loc, amount)?)
            }
        }
    };
}

// For values relative to the player base
macro_rules! create_stat_module_from_player_offset {
    ($name: ident, $off: expr, $t: ty) => {
        pub mod $name {
            #![allow(dead_code)]
            use super::get_player_base;
            use crate::error::Error;
            use crate::memory;

            use libc::pid_t;

            pub const NAME: &str = stringify!($name);

            pub fn get(pid: pid_t) -> Result<$t, Error> {
                let player_base = get_player_base(pid)?;
                let location = player_base + $off;
                Ok(memory::get_value_at_location(pid, location)?)
            }

            pub fn add(pid: pid_t, amount: $t) -> Result<$t, Error> {
                let player_base = get_player_base(pid)?;
                let location = player_base + $off;
                Ok(memory::add_value_at_location(pid, location, amount)?)
            }

            pub fn set(pid: pid_t, amount: $t) -> Result<$t, Error> {
                let player_base = get_player_base(pid)?;
                let location = player_base + $off;
                memory::set_value_at_location(pid, location, amount)?;
                Ok(amount)
            }

            pub fn sub(pid: pid_t, amount: $t) -> Result<$t, Error> {
                let player_base = get_player_base(pid)?;
                let location = player_base + $off;
                Ok(memory::sub_value_at_location(pid, location, amount)?)
            }
        }
    };
}

create_stat_module_from_player_offset!(health, 0x540, f32);
create_stat_module_from_player_offset!(armor, 0x548, f32);
create_stat_module_from_static_offset!(money, 0x0077ce50, i32);
create_stat_module_from_static_offset!(money_anim, 0x0077ce54, i32);

pub mod infinite_ammo {
    use libc::pid_t;
    use crate::{memory, util};
    use crate::error::Result;

    const LOC_TOTAL_OFFSET: u64 = 0x003428e6;
    const LOC_MAG_OFFSET: u64 = 0x003428b0;
    const INST_TOTAL: [u8;3] = [ 0xff, 0x4e, 0xc ];
    const INST_MAG: [u8;3] = [ 0x89, 0x46, 0x8 ];

    pub const NAME: &str = "Infinite Ammo";

    pub fn enable(pid: pid_t) -> Result<bool> {
        if !is_enabled(pid)? {
            let base = util::get_mem_base(pid)?;
            memory::fill_bytes(pid, base + LOC_TOTAL_OFFSET, 0x90, INST_TOTAL.len())?;
            memory::fill_bytes(pid, base + LOC_MAG_OFFSET, 0x90, INST_MAG.len())?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn disable(pid: pid_t) -> Result<bool> {
        if is_enabled(pid)? {
            let base = util::get_mem_base(pid)?;
            memory::write_bytes(pid, base + LOC_TOTAL_OFFSET, &INST_TOTAL)?;
            memory::write_bytes(pid, base + LOC_MAG_OFFSET, &INST_MAG)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn is_enabled(pid: pid_t) -> Result<bool> {
        let base = util::get_mem_base(pid)?;
        Ok(!memory::is_value_at_equal(pid, base + LOC_TOTAL_OFFSET, &INST_TOTAL)? && !memory::is_value_at_equal(pid, base + LOC_MAG_OFFSET, &INST_MAG)?)
    }
}

pub mod duplicate_ammo {
    use iced_x86::code_asm::*;
    use libc::pid_t;
    use crate::{error::Result, memory, util};

    const LOC_CAVE_OFFSET: u64 = 0x00efac31;
    const LOC_JMP_TO_CAVE_OFFSET: u64 = 0x003428af;
    const ORIGINAL_CODE: [u8;7] = [ 0x48, 0x89, 0x46, 0x08, 0x8B, 0x46, 0x0C ];
    const AOB: [u8;9] = [ 0x48, 0x89, 0x46, 0x08, 0x8b, 0x46, 0x0c, 0x85, 0xc0 ];

    pub const NAME: &str = "Duplicate Ammo";

    pub fn enable(pid: pid_t) -> Result<bool> {
        if !is_enabled(pid)? {
            let base = util::get_mem_base(pid)?;
            let mut asm = CodeAssembler::new(32).unwrap();
            asm.mov(ebx, (base + LOC_CAVE_OFFSET) as u32)?;
            asm.jmp(ebx)?;
            let jmp_to_cave_bytes = asm.assemble(base + LOC_JMP_TO_CAVE_OFFSET)?;
            memory::write_bytes(pid, base + LOC_JMP_TO_CAVE_OFFSET, &jmp_to_cave_bytes)?;

            // No need to rewrite the cave if it already exists :p
            if memory::is_value_at_equal(pid, base + LOC_CAVE_OFFSET, &[0])? {
                asm.reset();
                asm.mov(ebx, 0x2)?;
                asm.mul(ebx)?;
                asm.mov(dword_ptr(esi + 8), eax)?;
                asm.mov(eax, dword_ptr(esi + 0xc))?;
                asm.mov(ebx, (base + LOC_JMP_TO_CAVE_OFFSET) as u32 + jmp_to_cave_bytes.len() as u32)?;
                asm.jmp(ebx)?;
                let cave_bytes = asm.assemble(base + LOC_CAVE_OFFSET)?;
                memory::write_bytes(pid, base + LOC_CAVE_OFFSET, &cave_bytes)?;
            }
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn disable(pid: pid_t) -> Result<bool> {
        if is_enabled(pid)? {
            memory::write_bytes(pid, util::get_mem_base(pid)? + LOC_JMP_TO_CAVE_OFFSET, &ORIGINAL_CODE)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn is_enabled(pid: pid_t) -> Result<bool> {
        Ok(!memory::is_value_at_equal(pid, util::get_mem_base(pid)? + LOC_JMP_TO_CAVE_OFFSET, &ORIGINAL_CODE)?)
    }

    pub fn try_find_aob(pid: pid_t) -> Result<Vec<u64>> {
        util::try_find_aob(pid, &AOB)
    }
}

