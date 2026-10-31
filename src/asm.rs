#![allow(dead_code)]

// کدهای شرط پرش (نسخه‌ی near: 0F xx rel32)
pub const JO: u8 = 0x80;
pub const JNS: u8 = 0x89;
pub const JE: u8 = 0x84;
pub const JNE: u8 = 0x85;
pub const JGE: u8 = 0x8D;
pub const JS: u8 = 0x88;
pub const JA: u8 = 0x87;

// کدهای setcc
pub const SETE: u8 = 0x94;
pub const SETNE: u8 = 0x95;
pub const SETL: u8 = 0x9C;
pub const SETGE: u8 = 0x9D;
pub const SETLE: u8 = 0x9E;
pub const SETG: u8 = 0x9F;

pub struct Asm {
    pub code: Vec<u8>,
    labels: Vec<Option<usize>>,
    rel_fixups: Vec<(usize, usize)>,
    pub data_fixups: Vec<(usize, usize)>,
}

impl Asm {
    pub fn new() -> Self {
        Asm {
            code: Vec::new(),
            labels: Vec::new(),
            rel_fixups: Vec::new(),
            data_fixups: Vec::new(),
        }
    }

    pub fn new_label(&mut self) -> usize {
        self.labels.push(None);
        self.labels.len() - 1
    }

    pub fn bind(&mut self, l: usize) {
        self.labels[l] = Some(self.code.len());
    }

    pub fn raw(&mut self, b: &[u8]) {
        self.code.extend_from_slice(b);
    }

    pub fn patch_u32(&mut self, pos: usize, v: u32) {
        self.code[pos..pos + 4].copy_from_slice(&v.to_le_bytes());
    }

    fn rel32(&mut self, l: usize) {
        let pos = self.code.len();
        self.raw(&[0, 0, 0, 0]);
        self.rel_fixups.push((pos, l));
    }

    pub fn jmp(&mut self, l: usize) {
        self.raw(&[0xE9]);
        self.rel32(l);
    }

    pub fn jcc(&mut self, cc: u8, l: usize) {
        self.raw(&[0x0F, cc]);
        self.rel32(l);
    }

    pub fn call(&mut self, l: usize) {
        self.raw(&[0xE8]);
        self.rel32(l);
    }

    pub fn ret(&mut self) {
        self.raw(&[0xC3]);
    }

    pub fn syscall(&mut self) {
        self.raw(&[0x0F, 0x05]);
    }

    pub fn push_rax(&mut self) {
        self.raw(&[0x50]);
    }
    pub fn pop_rax(&mut self) {
        self.raw(&[0x58]);
    }
    pub fn push_rbp(&mut self) {
        self.raw(&[0x55]);
    }
    pub fn pop_rbp(&mut self) {
        self.raw(&[0x5D]);
    }

    pub fn mov_rbp_rsp(&mut self) {
        self.raw(&[0x48, 0x89, 0xE5]);
    }
    pub fn mov_rsp_rbp(&mut self) {
        self.raw(&[0x48, 0x89, 0xEC]);
    }

    /// sub rsp, imm32 ؛ موقعیت imm32 را برمی‌گرداند تا بعداً اصلاح شود
    pub fn sub_rsp_imm32(&mut self, v: u32) -> usize {
        self.raw(&[0x48, 0x81, 0xEC]);
        let pos = self.code.len();
        self.raw(&v.to_le_bytes());
        pos
    }

    pub fn add_rsp_imm32(&mut self, v: u32) {
        self.raw(&[0x48, 0x81, 0xC4]);
        self.raw(&v.to_le_bytes());
    }

    pub fn mov_rax_imm64(&mut self, v: u64) {
        self.raw(&[0x48, 0xB8]);
        self.raw(&v.to_le_bytes());
    }

    /// mov rax, <آدرس مطلق داده>؛ آدرس بعد از چیدمان نهایی پر می‌شود
    pub fn mov_rax_data(&mut self, data_off: usize) {
        self.raw(&[0x48, 0xB8]);
        let pos = self.code.len();
        self.raw(&[0; 8]);
        self.data_fixups.push((pos, data_off));
    }

    pub fn load_rax_rbp(&mut self, disp: i32) {
        self.raw(&[0x48, 0x8B, 0x85]);
        self.raw(&disp.to_le_bytes());
    }
    pub fn load_rcx_rbp(&mut self, disp: i32) {
        self.raw(&[0x48, 0x8B, 0x8D]);
        self.raw(&disp.to_le_bytes());
    }
    pub fn store_rbp_rax(&mut self, disp: i32) {
        self.raw(&[0x48, 0x89, 0x85]);
        self.raw(&disp.to_le_bytes());
    }

    pub fn mov_rcx_rax(&mut self) {
        self.raw(&[0x48, 0x89, 0xC1]);
    }
    pub fn mov_rax_rdx(&mut self) {
        self.raw(&[0x48, 0x89, 0xD0]);
    }

    /// mov rax, [rax+8]
    pub fn load_rax_rax_8(&mut self) {
        self.raw(&[0x48, 0x8B, 0x40, 0x08]);
    }

    pub fn add_rax_rcx(&mut self) {
        self.raw(&[0x48, 0x01, 0xC8]);
    }
    pub fn sub_rax_rcx(&mut self) {
        self.raw(&[0x48, 0x29, 0xC8]);
    }
    pub fn imul_rax_rcx(&mut self) {
        self.raw(&[0x48, 0x0F, 0xAF, 0xC1]);
    }
    pub fn add_rax_1(&mut self) {
        self.raw(&[0x48, 0x83, 0xC0, 0x01]);
    }
    pub fn neg_rax(&mut self) {
        self.raw(&[0x48, 0xF7, 0xD8]);
    }
    pub fn cqo(&mut self) {
        self.raw(&[0x48, 0x99]);
    }
    pub fn idiv_rcx(&mut self) {
        self.raw(&[0x48, 0xF7, 0xF9]);
    }
    pub fn cmp_rax_rcx(&mut self) {
        self.raw(&[0x48, 0x39, 0xC8]);
    }
    pub fn cmp_rcx_m1(&mut self) {
        self.raw(&[0x48, 0x83, 0xF9, 0xFF]);
    }
    pub fn test_rax_rax(&mut self) {
        self.raw(&[0x48, 0x85, 0xC0]);
    }
    pub fn test_rcx_rcx(&mut self) {
        self.raw(&[0x48, 0x85, 0xC9]);
    }
    pub fn xor_eax_eax(&mut self) {
        self.raw(&[0x31, 0xC0]);
    }
    pub fn xor_rax_1(&mut self) {
        self.raw(&[0x48, 0x83, 0xF0, 0x01]);
    }

    /// setcc al ؛ movzx eax, al
    pub fn setcc(&mut self, cc: u8) {
        self.raw(&[0x0F, cc, 0xC0]);
        self.raw(&[0x0F, 0xB6, 0xC0]);
    }

    /// بعد از تعیین همه‌ی برچسب‌ها، پرش‌ها را پر می‌کند
    pub fn finish(&mut self) -> Result<(), String> {
        for &(pos, l) in self.rel_fixups.iter() {
            let target = match self.labels[l] {
                Some(t) => t,
                None => return Err("خطای داخلی: برچسب بدون تعریف".to_string()),
            };
            let rel = target as i64 - (pos as i64 + 4);
            let bytes = (rel as i32).to_le_bytes();
            self.code[pos..pos + 4].copy_from_slice(&bytes);
        }
        Ok(())
    }
}
