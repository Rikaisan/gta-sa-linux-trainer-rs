use libc::{PTRACE_ATTACH, PTRACE_DETACH, pid_t, ptrace};

use crate::error::Errno;

pub fn attach(pid: pid_t) -> Result<(), Errno> {
    if unsafe { ptrace(PTRACE_ATTACH, pid, 0, 0) } < 0 {
        println!("Couldn't attach to the game, functionality may be limited to value changes only.");
        Err(Errno::get_last())
    } else {
        println!("Successfully attached to the game!");
        // if unsafe{ ptrace(PTRACE_CONT, pid) } < 0 {
        //     println!("Error continuing the game!");
        // }
        Ok(())
    }
}

pub fn detach(pid: pid_t) -> Result<(), Errno> {
    if unsafe { ptrace(PTRACE_DETACH, pid, 0, 0) } < 0 {
        println!("Couldn't detach from the game.");
        Err(Errno::get_last())
    } else {
        println!("Successfully detached from the game");
        Ok(())
    }
}