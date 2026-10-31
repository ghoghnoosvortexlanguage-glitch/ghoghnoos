pub const BASE: u64 = 0x400000;
pub const HEADERS: usize = 64 + 56;

fn u16le(v: &mut Vec<u8>, x: u16) {
    v.extend_from_slice(&x.to_le_bytes());
}
fn u32le(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_le_bytes());
}
fn u64le(v: &mut Vec<u8>, x: u64) {
    v.extend_from_slice(&x.to_le_bytes());
}

/// فایل ELF64 ایستا با یک بخش بارگذاری (خواندن+نوشتن+اجرا)
pub fn build_elf(code: &[u8], data: &[u8]) -> Vec<u8> {
    let total = HEADERS + code.len() + data.len();
    let mut v: Vec<u8> = Vec::with_capacity(total);

    // e_ident
    v.extend_from_slice(&[0x7F, b'E', b'L', b'F', 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    u16le(&mut v, 2); // ET_EXEC
    u16le(&mut v, 0x3E); // x86-64
    u32le(&mut v, 1);
    u64le(&mut v, BASE + HEADERS as u64); // نقطه‌ی شروع
    u64le(&mut v, 64); // e_phoff
    u64le(&mut v, 0); // e_shoff
    u32le(&mut v, 0); // flags
    u16le(&mut v, 64); // e_ehsize
    u16le(&mut v, 56); // e_phentsize
    u16le(&mut v, 1); // e_phnum
    u16le(&mut v, 64); // e_shentsize
    u16le(&mut v, 0); // e_shnum
    u16le(&mut v, 0); // e_shstrndx

    // program header
    u32le(&mut v, 1); // PT_LOAD
    u32le(&mut v, 7); // R+W+X
    u64le(&mut v, 0); // offset
    u64le(&mut v, BASE); // vaddr
    u64le(&mut v, BASE); // paddr
    u64le(&mut v, total as u64); // filesz
    u64le(&mut v, total as u64); // memsz
    u64le(&mut v, 0x1000); // align

    v.extend_from_slice(code);
    v.extend_from_slice(data);
    v
}
