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

    const LOC_TOTAL: u32 = 0x007428e6;
    const LOC_MAG: u32 = 0x007428b0;
    const INST_TOTAL: [u8;3] = [ 0xff, 0x4e, 0xc ];
    const INST_MAG: [u8;3] = [ 0x89, 0x46, 0x8 ];
    const NOP: [u8;3] = [0x90, 0x90, 0x90];

    pub fn enable(pid: pid_t) -> std::io::Result<bool> {
        if !memory::is_value_at_equal(pid, LOC_TOTAL as u64, &NOP)? && !memory::is_value_at_equal(pid, LOC_MAG as u64, &NOP)? {
            memory::write_bytes(pid, LOC_TOTAL as u64, &NOP)?;
            memory::write_bytes(pid, LOC_MAG as u64, &NOP)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn disable(pid: pid_t) -> std::io::Result<bool> {
        if !memory::is_value_at_equal(pid, LOC_TOTAL as u64, &INST_TOTAL)? && !memory::is_value_at_equal(pid, LOC_MAG as u64, &INST_MAG)? {
            memory::write_bytes(pid, LOC_TOTAL as u64, &INST_TOTAL)?;
            memory::write_bytes(pid, LOC_MAG as u64, &INST_MAG)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

