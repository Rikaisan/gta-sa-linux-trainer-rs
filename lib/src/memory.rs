use std::{fs::{File, OpenOptions}, io::{Read, Seek, Write}, ops::{Add, Sub}};

use libc::{iovec, pid_t, process_vm_readv, process_vm_writev};

use crate::{
    casting::{CVoidPtr, ToCVoidPtr},
    error::Errno,
};

pub fn get_value_at_location<T>(pid: pid_t, location: u32) -> Result<T, Errno>
where
    T: Default + CVoidPtr,
{
    let mut value: T = T::default();

    let local = iovec {
        iov_base: value.cvoid_ptr(),
        iov_len: size_of::<T>(),
    };

    let remote = iovec {
        iov_base: location.to_cvoid_ptr(),
        iov_len: size_of::<T>(),
    };

    let readn;
    unsafe {
        readn = process_vm_readv(
            pid,
            &raw const local,
            1,
            &raw const remote,
            1,
            0,
        );
    }

    if readn == -1 {
        return Err(Errno::get_last());
    }

    Ok(value)
}

pub fn set_value_at_location<T>(pid: pid_t, location: u32, mut value: T) -> Result<isize, Errno>
where
    T: CVoidPtr,
{
    let local = iovec {
        iov_base: value.cvoid_ptr(),
        iov_len: size_of::<T>(),
    };

    let remote = iovec {
        iov_base: location.to_cvoid_ptr(),
        iov_len: size_of::<T>(),
    };

    let writen;
    unsafe {
        writen = process_vm_writev(
            pid,
            &raw const local,
            1,
            &raw const remote,
            1,
            0,
        );
    }

    if writen == -1 {
        return Err(Errno::get_last());
    }

    Ok(writen)
}

pub fn add_value_at_location<T>(pid: pid_t, location: u32, value: T) -> Result<T, Errno>
where
    T: Default + Copy + Add<T, Output = T> + CVoidPtr,
{
    let current: T = get_value_at_location(pid, location)?;
    let new_value = current + value;
    set_value_at_location(pid, location, new_value)?;
    Ok(new_value)
}

pub fn sub_value_at_location<T>(pid: pid_t, location: u32, value: T) -> Result<T, Errno>
where
    T: Default + Copy + Sub<T, Output = T> + CVoidPtr,
{
    let current: T = get_value_at_location(pid, location)?;
    let new_value = current - value;
    set_value_at_location(pid, location, new_value)?;
    Ok(new_value)
}

// Use for instruction overriding
pub fn read_bytes(pid: pid_t, location: u64, len: usize) -> std::io::Result<Vec<u8>> {
    let mut file = File::open(format!("/proc/{pid}/mem"))?;
    file.seek(std::io::SeekFrom::Start(location))?;
    let mut buf = vec![0;len];
    file.read_exact(&mut buf)?;
    Ok(buf)
}

// Use for instruction overriding
pub fn write_bytes(pid: pid_t, location: u64, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = OpenOptions::new().write(true).open(format!("/proc/{pid}/mem"))?;
    file.seek(std::io::SeekFrom::Start(location))?;
    file.write_all(bytes)
}

// Use for instruction overriding
pub fn fill_bytes(pid: pid_t, location: u64, byte: u8, len: usize) -> std::io::Result<()> {
    let mut file = OpenOptions::new().write(true).open(format!("/proc/{pid}/mem"))?;
    file.seek(std::io::SeekFrom::Start(location))?;
    let buf = [byte];
    for _ in 0..len {
        file.write_all(&buf)?;
    }
    Ok(())
}

pub fn is_value_at_equal(pid: pid_t, location: u64, bytes: &[u8]) -> std::io::Result<bool> {
    Ok(read_bytes(pid, location, bytes.len())? == bytes)
}