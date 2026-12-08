#![no_std]

pub const PT_LOAD: u32 = 1;

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct ElfHeader {
    pub ident: [u8; 16],
    pub elf_type: u16,
    pub machine: u16,
    pub version: u32,
    pub entry: u64,
    pub phoff: u64,
    pub shoff: u64,
    pub flags: u32,
    pub ehsize: u16,
    pub phentsize: u16,
    pub phnum: u16,
    pub shentsize: u16,
    pub shnum: u16,
    pub shstrndx: u16,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct ProgramHeader {
    pub seg_type: u32,
    pub flags: u32,
    pub offset: u64,
    pub vaddr: u64,
    pub paddr: u64,
    pub filesz: u64,
    pub memsz: u64,
    pub align: u64,
}

#[derive(Clone, Copy)]
pub struct Segment<'a> {
    pub vaddr: u64,
    pub paddr: u64,
    pub memsz: u64,
    pub flags: u32,
    pub data: &'a [u8],
}

pub struct Elf<'a> {
    data: &'a [u8],
    pub entry: u64,
    pub osabi: u8,
    phoff: usize,
    phnum: usize,
    phentsize: usize,
}

impl<'a> Elf<'a> {
    pub fn parse(data: &'a [u8]) -> Option<Self> {
        if data.len() < size_of::<ElfHeader>() {
            return None;
        }
        let header = unsafe { core::ptr::read_unaligned(data.as_ptr() as *const ElfHeader) };
        let ident = header.ident;
        if ident[0..4] != [0x7F, b'E', b'L', b'F'] || ident[4] != 2 {
            return None;
        }
        let phoff = header.phoff as usize;
        let phnum = header.phnum as usize;
        let phentsize = header.phentsize as usize;
        if phentsize < size_of::<ProgramHeader>() {
            return None;
        }
        let end = phnum.checked_mul(phentsize)?.checked_add(phoff)?;
        if end > data.len() {
            return None;
        }
        Some(Elf {
            data,
            entry: header.entry,
            osabi: ident[7],
            phoff,
            phnum,
            phentsize,
        })
    }

    pub fn program_header(&self, i: usize) -> ProgramHeader {
        let ptr = unsafe { self.data.as_ptr().add(self.phoff + i * self.phentsize) };
        unsafe { core::ptr::read_unaligned(ptr as *const ProgramHeader) }
    }

    pub fn load_segments(&self) -> impl Iterator<Item = Option<Segment<'a>>> + '_ {
        (0..self.phnum)
            .map(|i| self.program_header(i))
            .filter(|ph| ph.seg_type == PT_LOAD)
            .map(|ph| {
                let start = ph.offset as usize;
                let end = start.checked_add(ph.filesz as usize)?;
                if ph.filesz > ph.memsz {
                    return None;
                }
                Some(Segment {
                    vaddr: ph.vaddr,
                    paddr: ph.paddr,
                    memsz: ph.memsz,
                    flags: ph.flags,
                    data: self.data.get(start..end)?,
                })
            })
    }
}
