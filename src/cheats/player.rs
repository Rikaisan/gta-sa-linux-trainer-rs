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