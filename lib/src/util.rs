use std::{collections::HashMap, fs::read_to_string, result, str::FromStr};
use libc::pid_t;
use sysinfo::System;

use crate::{error::{Error, Result}, memory};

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

#[derive(Debug)]
pub struct Perms {
    pub r: bool,
    pub w: bool,
    pub x: bool,
}

impl Perms {
    fn new(perms: &str) -> Self {
        Self {
            r: perms.contains('r'),
            w: perms.contains('w'),
            x: perms.contains('x')
        }
    }
}

#[derive(Debug)]
pub struct MemMap {
    pub start: u64,
    pub end: u64,
    pub size: usize,
    pub offset: u64,
    pub perms: Perms,
    pub dev: String,
    pub inode: u64,
    pub pathname: String,
}

impl FromStr for MemMap {
    type Err = Error;

    fn from_str(s: &str) -> result::Result<Self, Self::Err> {
        let mut it = s.split_whitespace();
        let range = it.next().ok_or(Error::MemMapParse)?.split('-').collect::<Vec<_>>();
        let perms = it.next().ok_or(Error::MemMapParse)?;
        let offset = it.next().ok_or(Error::MemMapParse)?;
        let dev = it.next().ok_or(Error::MemMapParse)?;
        let inode = it.next().ok_or(Error::MemMapParse)?;
        let path = it.filter_map(|s| if !s.is_empty() { Some(format!("{s} ")) } else { None }).collect::<String>();

        let start = u64::from_str_radix(range[0], 16).map_err(|_| Error::MemMapParse)?;
        let end = u64::from_str_radix(range[1], 16).map_err(|_| Error::MemMapParse)?;
        Ok(Self {
            start,
            end,
            size: (end - start) as usize,
            offset: u64::from_str_radix(offset, 16).map_err(|_| Error::MemMapParse)?,
            perms: Perms::new(perms),
            dev: dev.into(),
            inode: inode.parse::<u64>().map_err(|_| Error::MemMapParse)?,
            pathname: path.trim_end().into()
        })
    }
}

pub fn get_mem_maps(pid: pid_t) -> Result<Vec<MemMap>> {
    read_to_string(format!("/proc/{pid}/maps"))?
        .split('\n')
        .filter(|line| !line.is_empty())
        .map(|line| MemMap::from_str(line))
        .collect::<Result<Vec<MemMap>>>()
        .map_err(|_| Error::MemMapParse)
}

pub fn find_main_mem_map(pid: pid_t) -> Result<MemMap> {
    let maps = get_mem_maps(pid)?;
    maps.into_iter().find(|map|
        map.perms.r && map.perms.w && map.perms.x
        && !map.pathname.is_empty()
        && !map.pathname.contains(".dll")
        && !map.pathname.contains(".so")
        && !map.pathname.contains(".drv")
        && !map.pathname.contains("(deleted)")
    ).ok_or(Error::MemMapParse)
}

#[derive(Debug)]
pub struct AddressRange {
    pub start: u64,
    pub end: u64,
    pub size: usize,
}

pub fn get_free_area(pid: pid_t, map: &MemMap) -> Result<AddressRange> {
    let bytes = memory::read_bytes(pid, map.start, map.size)?;
    let first_non_zero = bytes.into_iter().rev().enumerate().find(|byte| byte.1 != 0).expect("The whole memory region is 0!");
    Ok(AddressRange {
        start: map.end - first_non_zero.0 as u64,
        end: map.end,
        size: first_non_zero.0,
    })
}
