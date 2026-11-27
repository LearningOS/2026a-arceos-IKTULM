use crate::VM_ENTRY;
use axhal::mem::PAGE_SIZE_4K;
use axhal::paging::MappingFlags;
use axmm::AddrSpace;
use std::fs::File;
use std::io::{self, Read};

pub fn load_vm_image(fname: &str, uspace: &mut AddrSpace) -> io::Result<()> {
    let mut buf = [0u8; PAGE_SIZE_4K + 1];
    let actual_size = load_file(fname, &mut buf)?;
    if actual_size == 0 {
        return Err(axerrno::AxError::InvalidInput.into());
    }
    if actual_size > PAGE_SIZE_4K {
        return Err(axerrno::AxError::OutOfRange.into());
    }

    uspace
        .map_alloc(
            VM_ENTRY.into(),
            PAGE_SIZE_4K,
            MappingFlags::READ | MappingFlags::WRITE | MappingFlags::EXECUTE | MappingFlags::USER,
            true,
        )
        .unwrap();
    uspace.write(VM_ENTRY.into(), &buf[..actual_size])
}

fn load_file(fname: &str, buf: &mut [u8]) -> io::Result<usize> {
    ax_println!("app: {}", fname);
    let mut file = File::open(fname)?;
    let mut total = 0;
    while total < buf.len() {
        let n = file.read(&mut buf[total..])?;
        if n == 0 {
            break;
        }
        total += n;
    }
    Ok(total)
}
