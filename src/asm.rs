#![allow(dead_code)]

// کدهای شرط پرش (نسخه‌ی near: 0F xx rel32)
pub const JO: u8 = 0x80;
pub const JNS: u8 = 0x89;
pub const JE: u8 = 0x84;
pub const JNE: u8 = 0x85;
pub const JGE: u8 = 0x8D;
pub const JS: u8 = 0x88;
pub const JA: u8 = 0x87;
pub const JB: u8 = 0x82;
pub const JAE: u8 = 0x83;
pub const JBE: u8 = 0x86;
pub const JL: u8 = 0x8C;
pub const JLE: u8 = 0x8E;
pub const JG: u8 = 0x8F;
pub const JP: u8 = 0x8A;
pub const JNP: u8 = 0x8B;

// کدهای setcc
pub const SETE: u8 = 0x94;
pub const SETNE: u8 = 0x95;
pub const SETL: u8 = 0x9C;
pub const SETGE: u8 = 0x9D;
pub const SETLE: u8 = 0x9E;
pub const SETG: u8 = 0x9F;
pub const SETB: u8 = 0x92;
pub const SETAE: u8 = 0x93;
pub const SETBE: u8 = 0x96;
pub const SETA: u8 = 0x97;
pub const SETNP: u8 = 0x9B;
pub const SETP: u8 = 0x9A;

// شماره‌ی ثبات‌های ۶۴ بیتی
pub const RAX: u8 = 0;
pub const RCX: u8 = 1;
pub const RDX: u8 = 2;
pub const RBX: u8 = 3;
pub const RSP: u8 = 4;
pub const RBP: u8 = 5;
pub const RSI: u8 = 6;
pub const RDI: u8 = 7;
pub const R8: u8 = 8;
pub const R9: u8 = 9;
pub const R10: u8 = 10;
pub const R11: u8 = 11;
pub const R12: u8 = 12;
pub const R13: u8 = 13;
pub const R14: u8 = 14;
pub const R15: u8 = 15;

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

    // ---- رمزگذار عمومی: REX.W + ModRM با disp32 (ساده و یکنواخت) ----

    fn rex(&mut self, w: bool, reg: u8, index: u8, base: u8) {
        let b = 0x40 | ((w as u8) << 3) | (((reg >> 3) & 1) << 2) | (((index >> 3) & 1) << 1) | ((base >> 3) & 1);
        self.raw(&[b]);
    }

    /// ModRM حافظه‌ای [base+disp32]
    fn mem(&mut self, reg: u8, base: u8, disp: i32) {
        self.raw(&[0x80 | ((reg & 7) << 3) | (base & 7)]);
        if base & 7 == 4 {
            self.raw(&[0x24]); // SIB برای rsp/r12
        }
        self.raw(&disp.to_le_bytes());
    }

    /// ModRM حافظه‌ای [base+index*8+disp32]
    fn mem_idx(&mut self, reg: u8, base: u8, index: u8, disp: i32) {
        self.raw(&[0x80 | ((reg & 7) << 3) | 4, 0xC0 | ((index & 7) << 3) | (base & 7)]);
        self.raw(&disp.to_le_bytes());
    }

    fn rr(&mut self, op: u8, dst: u8, src: u8) {
        self.rex(true, src, 0, dst);
        self.raw(&[op, 0xC0 | ((src & 7) << 3) | (dst & 7)]);
    }

    /// mov dst, src
    pub fn mov(&mut self, dst: u8, src: u8) {
        self.rr(0x89, dst, src);
    }
    pub fn add(&mut self, dst: u8, src: u8) {
        self.rr(0x01, dst, src);
    }
    pub fn sub(&mut self, dst: u8, src: u8) {
        self.rr(0x29, dst, src);
    }
    pub fn cmp(&mut self, a: u8, b: u8) {
        self.rr(0x39, a, b);
    }
    pub fn test(&mut self, a: u8, b: u8) {
        self.rr(0x85, a, b);
    }
    pub fn and(&mut self, dst: u8, src: u8) {
        self.rr(0x21, dst, src);
    }
    pub fn or(&mut self, dst: u8, src: u8) {
        self.rr(0x09, dst, src);
    }
    pub fn xor(&mut self, dst: u8, src: u8) {
        self.rr(0x31, dst, src);
    }

    /// عملیات با مقدار فوری: /0 add، /5 sub، /7 cmp، /4 and
    fn ri(&mut self, ext: u8, dst: u8, v: i32) {
        self.rex(true, 0, 0, dst);
        self.raw(&[0x81, 0xC0 | (ext << 3) | (dst & 7)]);
        self.raw(&v.to_le_bytes());
    }
    pub fn addi(&mut self, dst: u8, v: i32) {
        self.ri(0, dst, v);
    }
    pub fn subi(&mut self, dst: u8, v: i32) {
        self.ri(5, dst, v);
    }
    pub fn cmpi(&mut self, dst: u8, v: i32) {
        self.ri(7, dst, v);
    }
    pub fn andi(&mut self, dst: u8, v: i32) {
        self.ri(4, dst, v);
    }

    /// mov dst, imm64
    pub fn movi(&mut self, dst: u8, v: i64) {
        self.rex(true, 0, 0, dst);
        self.raw(&[0xB8 + (dst & 7)]);
        self.raw(&v.to_le_bytes());
    }

    /// mov dst, [base+disp]
    pub fn ld(&mut self, dst: u8, base: u8, disp: i32) {
        self.rex(true, dst, 0, base);
        self.raw(&[0x8B]);
        self.mem(dst, base, disp);
    }
    /// mov [base+disp], src
    pub fn st(&mut self, base: u8, disp: i32, src: u8) {
        self.rex(true, src, 0, base);
        self.raw(&[0x89]);
        self.mem(src, base, disp);
    }
    /// mov dst, [base+index*8+disp]
    pub fn ldx(&mut self, dst: u8, base: u8, index: u8, disp: i32) {
        self.rex(true, dst, index, base);
        self.raw(&[0x8B]);
        self.mem_idx(dst, base, index, disp);
    }
    /// mov [base+index*8+disp], src
    pub fn stx(&mut self, base: u8, index: u8, disp: i32, src: u8) {
        self.rex(true, src, index, base);
        self.raw(&[0x89]);
        self.mem_idx(src, base, index, disp);
    }
    /// lea dst, [base+disp]
    pub fn lea(&mut self, dst: u8, base: u8, disp: i32) {
        self.rex(true, dst, 0, base);
        self.raw(&[0x8D]);
        self.mem(dst, base, disp);
    }
    /// lea dst, [base+index*8+disp]
    pub fn leax(&mut self, dst: u8, base: u8, index: u8, disp: i32) {
        self.rex(true, dst, index, base);
        self.raw(&[0x8D]);
        self.mem_idx(dst, base, index, disp);
    }
    /// movzx dst, byte [base+disp]
    pub fn ldb(&mut self, dst: u8, base: u8, disp: i32) {
        self.rex(true, dst, 0, base);
        self.raw(&[0x0F, 0xB6]);
        self.mem(dst, base, disp);
    }
    /// mov byte [base+disp], src8
    pub fn stb(&mut self, base: u8, disp: i32, src: u8) {
        self.rex(false, src, 0, base);
        self.raw(&[0x88]);
        self.mem(src, base, disp);
    }
    /// inc qword [base+disp]
    pub fn incm(&mut self, base: u8, disp: i32) {
        self.rex(true, 0, 0, base);
        self.raw(&[0xFF]);
        self.mem(0, base, disp);
    }
    pub fn push(&mut self, r: u8) {
        if r >= 8 {
            self.raw(&[0x41]);
        }
        self.raw(&[0x50 + (r & 7)]);
    }
    pub fn pop(&mut self, r: u8) {
        if r >= 8 {
            self.raw(&[0x41]);
        }
        self.raw(&[0x58 + (r & 7)]);
    }
    /// call qword [base+disp]
    pub fn call_mem(&mut self, base: u8, disp: i32) {
        self.rex(false, 2, 0, base);
        self.raw(&[0xFF]);
        self.mem(2, base, disp);
    }
    /// mov dst, <آدرس مطلق داده>
    pub fn mov_data(&mut self, dst: u8, data_off: usize) {
        self.rex(true, 0, 0, dst);
        self.raw(&[0xB8 + (dst & 7)]);
        let pos = self.code.len();
        self.raw(&[0; 8]);
        self.data_fixups.push((pos, data_off));
    }
    /// mov dst, <آدرس برچسب کد> (برای اشاره‌گر تابع)
    pub fn lea_label(&mut self, dst: u8, l: usize) {
        // lea dst, [rip+rel32]
        self.rex(true, dst, 0, 0);
        self.raw(&[0x8D, 0x05 | ((dst & 7) << 3)]);
        self.rel32(l);
    }
    /// shl/sar/shr dst, imm8 (/4، /7، /5)
    pub fn shli(&mut self, dst: u8, n: u8) {
        self.rex(true, 0, 0, dst);
        self.raw(&[0xC1, 0xE0 | (dst & 7), n]);
    }
    pub fn shri(&mut self, dst: u8, n: u8) {
        self.rex(true, 0, 0, dst);
        self.raw(&[0xC1, 0xE8 | (dst & 7), n]);
    }
    pub fn sari(&mut self, dst: u8, n: u8) {
        self.rex(true, 0, 0, dst);
        self.raw(&[0xC1, 0xF8 | (dst & 7), n]);
    }
    /// shl dst, cl / shr dst, cl
    pub fn shl_cl(&mut self, dst: u8) {
        self.rex(true, 0, 0, dst);
        self.raw(&[0xD3, 0xE0 | (dst & 7)]);
    }
    pub fn sar_cl(&mut self, dst: u8) {
        self.rex(true, 0, 0, dst);
        self.raw(&[0xD3, 0xF8 | (dst & 7)]);
    }
    pub fn shr_cl(&mut self, dst: u8) {
        self.rex(true, 0, 0, dst);
        self.raw(&[0xD3, 0xE8 | (dst & 7)]);
    }
    /// imul dst, src
    pub fn imul(&mut self, dst: u8, src: u8) {
        self.rex(true, dst, 0, src);
        self.raw(&[0x0F, 0xAF, 0xC0 | ((dst & 7) << 3) | (src & 7)]);
    }
    /// rep movsb / repe cmpsb
    pub fn rep_movsb(&mut self) {
        self.raw(&[0xF3, 0xA4]);
    }
    /// rep movsq (rcx کلمه‌ی ۸ بایتی)
    pub fn rep_movsq(&mut self) {
        self.raw(&[0xF3, 0x48, 0xA5]);
    }

    // ---- SSE2 برای Float: مقدار در rax به‌صورت بیت‌های f64 ----
    /// movq xmm, r64
    pub fn movq_xr(&mut self, x: u8, r: u8) {
        self.raw(&[0x66]);
        self.rex(true, x, 0, r);
        self.raw(&[0x0F, 0x6E, 0xC0 | ((x & 7) << 3) | (r & 7)]);
    }
    /// movq r64, xmm
    pub fn movq_rx(&mut self, r: u8, x: u8) {
        self.raw(&[0x66]);
        self.rex(true, x, 0, r);
        self.raw(&[0x0F, 0x7E, 0xC0 | ((x & 7) << 3) | (r & 7)]);
    }
    /// op xmm_a, xmm_b با پیشوند F2 (add 58، mul 59، sub 5C، div 5E، sqrt 51)
    pub fn sd(&mut self, op: u8, a: u8, b: u8) {
        self.raw(&[0xF2, 0x0F, op, 0xC0 | ((a & 7) << 3) | (b & 7)]);
    }
    /// ucomisd xmm_a, xmm_b
    pub fn ucomisd(&mut self, a: u8, b: u8) {
        self.raw(&[0x66, 0x0F, 0x2E, 0xC0 | ((a & 7) << 3) | (b & 7)]);
    }
    /// cvtsi2sd xmm, r64
    pub fn cvtsi2sd(&mut self, x: u8, r: u8) {
        self.raw(&[0xF2]);
        self.rex(true, x, 0, r);
        self.raw(&[0x0F, 0x2A, 0xC0 | ((x & 7) << 3) | (r & 7)]);
    }
    /// cvttsd2si r64, xmm
    pub fn cvttsd2si(&mut self, r: u8, x: u8) {
        self.raw(&[0xF2]);
        self.rex(true, r, 0, x);
        self.raw(&[0x0F, 0x2C, 0xC0 | ((r & 7) << 3) | (x & 7)]);
    }
    /// roundsd xmm_a, xmm_b, mode (SSE4.1؛ 3 = به سمت صفر)
    pub fn roundsd(&mut self, a: u8, b: u8, mode: u8) {
        self.raw(&[0x66, 0x0F, 0x3A, 0x0B, 0xC0 | ((a & 7) << 3) | (b & 7), mode]);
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

/// اجرای اسکریپت دستورهای tests/selfhost/asm_script.txt؛ خروجی هگز کد و جای‌گیری‌های داده (همان قالب selfhost/asm.qq)
#[cfg(test)]
pub fn run_script(script: &str) -> String {
    let mut a = Asm::new();
    let mut elf = false;
    for line in script.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.is_empty() || w[0].starts_with('#') {
            continue;
        }
        let n = |i: usize| -> i64 { w[i].parse::<i64>().unwrap() };
        let r = |i: usize| -> u8 { n(i) as u8 };
        let d = |i: usize| -> i32 { n(i) as i32 };
        match w[0] {
            "label" => {
                a.new_label();
            }
            "bind" => a.bind(n(1) as usize),
            "raw" => a.raw(&w[1..].iter().map(|x| x.parse::<u8>().unwrap()).collect::<Vec<u8>>()),
            "nop" => a.raw(&[0x90]),
            "patch_u32" => a.patch_u32(n(1) as usize, n(2) as u32),
            "jmp" => a.jmp(n(1) as usize),
            "jcc" => a.jcc(r(1), n(2) as usize),
            "call" => a.call(n(1) as usize),
            "ret" => a.ret(),
            "syscall" => a.syscall(),
            "push_rax" => a.push_rax(),
            "pop_rax" => a.pop_rax(),
            "push_rbp" => a.push_rbp(),
            "pop_rbp" => a.pop_rbp(),
            "mov_rbp_rsp" => a.mov_rbp_rsp(),
            "mov_rsp_rbp" => a.mov_rsp_rbp(),
            "sub_rsp_imm32" => {
                a.sub_rsp_imm32(n(1) as u32);
            }
            "add_rsp_imm32" => a.add_rsp_imm32(n(1) as u32),
            "mov_rax_imm64" => a.mov_rax_imm64(n(1) as u64),
            "mov_rax_data" => a.mov_rax_data(n(1) as usize),
            "load_rax_rbp" => a.load_rax_rbp(d(1)),
            "load_rcx_rbp" => a.load_rcx_rbp(d(1)),
            "store_rbp_rax" => a.store_rbp_rax(d(1)),
            "mov_rcx_rax" => a.mov_rcx_rax(),
            "mov_rax_rdx" => a.mov_rax_rdx(),
            "load_rax_rax_8" => a.load_rax_rax_8(),
            "add_rax_rcx" => a.add_rax_rcx(),
            "sub_rax_rcx" => a.sub_rax_rcx(),
            "imul_rax_rcx" => a.imul_rax_rcx(),
            "add_rax_1" => a.add_rax_1(),
            "neg_rax" => a.neg_rax(),
            "cqo" => a.cqo(),
            "idiv_rcx" => a.idiv_rcx(),
            "cmp_rax_rcx" => a.cmp_rax_rcx(),
            "cmp_rcx_m1" => a.cmp_rcx_m1(),
            "test_rax_rax" => a.test_rax_rax(),
            "test_rcx_rcx" => a.test_rcx_rcx(),
            "xor_eax_eax" => a.xor_eax_eax(),
            "xor_rax_1" => a.xor_rax_1(),
            "setcc" => a.setcc(r(1)),
            "mov" => a.mov(r(1), r(2)),
            "add" => a.add(r(1), r(2)),
            "sub" => a.sub(r(1), r(2)),
            "cmp" => a.cmp(r(1), r(2)),
            "test" => a.test(r(1), r(2)),
            "and" => a.and(r(1), r(2)),
            "or" => a.or(r(1), r(2)),
            "xor" => a.xor(r(1), r(2)),
            "imul" => a.imul(r(1), r(2)),
            "addi" => a.addi(r(1), d(2)),
            "subi" => a.subi(r(1), d(2)),
            "cmpi" => a.cmpi(r(1), d(2)),
            "andi" => a.andi(r(1), d(2)),
            "movi" => a.movi(r(1), n(2)),
            "ld" => a.ld(r(1), r(2), d(3)),
            "st" => a.st(r(1), d(2), r(3)),
            "ldx" => a.ldx(r(1), r(2), r(3), d(4)),
            "stx" => a.stx(r(1), r(2), d(3), r(4)),
            "lea" => a.lea(r(1), r(2), d(3)),
            "leax" => a.leax(r(1), r(2), r(3), d(4)),
            "ldb" => a.ldb(r(1), r(2), d(3)),
            "stb" => a.stb(r(1), d(2), r(3)),
            "incm" => a.incm(r(1), d(2)),
            "push" => a.push(r(1)),
            "pop" => a.pop(r(1)),
            "call_mem" => a.call_mem(r(1), d(2)),
            "mov_data" => a.mov_data(r(1), n(2) as usize),
            "lea_label" => a.lea_label(r(1), n(2) as usize),
            "shli" => a.shli(r(1), r(2)),
            "shri" => a.shri(r(1), r(2)),
            "sari" => a.sari(r(1), r(2)),
            "shl_cl" => a.shl_cl(r(1)),
            "sar_cl" => a.sar_cl(r(1)),
            "shr_cl" => a.shr_cl(r(1)),
            "rep_movsb" => a.rep_movsb(),
            "rep_movsq" => a.rep_movsq(),
            "movq_xr" => a.movq_xr(r(1), r(2)),
            "movq_rx" => a.movq_rx(r(1), r(2)),
            "sd" => a.sd(r(1), r(2), r(3)),
            "ucomisd" => a.ucomisd(r(1), r(2)),
            "cvtsi2sd" => a.cvtsi2sd(r(1), r(2)),
            "cvttsd2si" => a.cvttsd2si(r(1), r(2)),
            "roundsd" => a.roundsd(r(1), r(2), r(3)),
            "finish" => a.finish().unwrap(),
            "elf" => elf = true,
            other => panic!("unknown instruction {}", other),
        }
    }
    let mut out = String::new();
    for (i, b) in a.code.iter().enumerate() {
        out.push_str(&format!("{:02x}", b));
        if i % 32 == 31 {
            out.push('\n');
        }
    }
    out.push('\n');
    for (p, o) in &a.data_fixups {
        out.push_str(&format!("data {} {}\n", p, o));
    }
    if elf {
        // فایل ELF با همین کد و ۵ بایت داده: سرآیندها و طول
        let f = crate::elf::build_elf(&a.code, &[1, 2, 3, 4, 5]);
        let h: String = f[..120].iter().map(|b| format!("{:02x}", b)).collect();
        let tail: String = f[f.len() - 8..].iter().map(|b| format!("{:02x}", b)).collect();
        out.push_str(&format!("elf {} {} {}\n", f.len(), h, tail));
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn script_matches_expected() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/selfhost/");
        let script = std::fs::read_to_string(format!("{}asm_script.txt", dir)).unwrap();
        let got = super::run_script(&script);
        let path = format!("{}asm_expected.txt", dir);
        if std::env::var("QQ_BLESS").is_ok() {
            std::fs::write(&path, &got).unwrap();
        }
        assert_eq!(got, std::fs::read_to_string(&path).unwrap());
    }
}
