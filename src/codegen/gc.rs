// زبان ققنوس — مجوز ققنوس (LICENSE). حافظه‌ی کد بومی: تخصیص‌دهنده با کلاس اندازه + جمع‌آوری زباله‌ی محافظه‌کار (D-058).
//
// heap به صفحه‌های ۶۴ کیلوبایتی تقسیم می‌شود. هر صفحه‌ی کوچک فقط بلوک‌های یک اندازه (۱۶ تا ۳۲۷۶۸ بایت) دارد؛ بلوک بزرگ‌تر
// چند صفحه‌ی پشت‌سرهم می‌گیرد. وقتی از آخرین جمع‌آوری به اندازه‌ی آستانه تخصیص شد، جمع‌آوری اجرا می‌شود:
//   ریشه‌ها = پشته‌ی ماشین (شامل ثبات‌ها که اول push می‌شوند) و بخش داده (متغیرهای سراسری).
//   هر کلمه‌ای که به درون یک بلوک زنده‌ی heap اشاره کند آن بلوک را علامت می‌زند و محتوای بلوک هم همین‌طور پیمایش می‌شود.
//   «محافظه‌کار» یعنی عددی که شبیه نشانی است فقط ممکن است زباله‌ای را نگه دارد؛ هرگز مقدار زنده‌ای آزاد نمی‌شود.
// بلوک‌های علامت‌نخورده به فهرست آزاد برمی‌گردند. کد تولیدشده هیچ تغییری نمی‌خواهد.
//
// r15 = نشانی ناحیه‌ی فراداده (META_*) در تمام اجرای برنامه.

use super::*;

const PAGE: i64 = 1 << 16;
const HEAP: i64 = 1 << 33;
const M_START: i32 = 0;
const M_END: i32 = 8;
const M_TOP: i32 = 16;
const M_SINCE: i32 = 24;
const M_THRESH: i32 = 32;
const M_STACK: i32 = 40;
const M_DATA: i32 = 48;
const M_DATA_END: i32 = 56;
const M_MS_BASE: i32 = 64;
const M_MS_TOP: i32 = 72;
const M_MARKS: i32 = 88;
pub(super) const M_STACK_LIMIT: i32 = 80;
pub(super) const M_DEPTH: i32 = 240;
const M_HEADS: i32 = 96; // + 8 * کلاس (۴ تا ۱۵)
const M_LARGE: i32 = 232;
const M_PT: i32 = 4096; // جدول صفحه‌ها: ۸ بایت برای هر صفحه
const META_SIZE: i64 = 2 << 20;
const MIN_THRESH: i64 = 64 << 20;

impl Gen {
    fn mmap(&mut self, size: i64) {
        self.a.xor(RDI, RDI);
        self.a.movi(RSI, size);
        self.a.movi(RDX, 3); // READ|WRITE
        self.a.movi(R10, 0x4022); // PRIVATE|ANONYMOUS|NORESERVE
        self.a.movi(R8, -1);
        self.a.xor(R9, R9);
        self.a.movi(RAX, 9);
        self.a.syscall();
        self.a.test(RAX, RAX);
        let oom = self.rt.oom;
        self.a.jcc(JS, oom);
    }

    /// آغاز برنامه: rbx = rsp اولیه
    pub(super) fn gen_heap_init(&mut self) {
        self.mmap(META_SIZE);
        self.a.mov(R15, RAX);
        self.a.st(R15, M_STACK, RBX);
        self.mmap(HEAP + PAGE);
        self.a.addi(RAX, (PAGE - 1) as i32);
        self.a.andi(RAX, -(PAGE as i32));
        self.a.st(R15, M_START, RAX);
        self.a.st(R15, M_TOP, RAX);
        self.a.movi(RCX, HEAP);
        self.a.add(RAX, RCX);
        self.a.st(R15, M_END, RAX);
        self.mmap(HEAP / 16);
        self.a.st(R15, M_MARKS, RAX);
        self.mmap(HEAP / 2);
        self.a.st(R15, M_MS_BASE, RAX);
        self.a.st(R15, M_MS_TOP, RAX);
        self.a.movi(RAX, MIN_THRESH);
        self.a.st(R15, M_THRESH, RAX);
        // مرز پشته: rsp اولیه - (حد پشته‌ی سیستم - ۲۵۶ کیلوبایت)؛ حد نامحدود یا خیلی بزرگ = ۱ گیگابایت
        self.a.subi(RSP, 16);
        self.a.movi(RDI, 3); // RLIMIT_STACK
        self.a.mov(RSI, RSP);
        self.a.movi(RAX, 97); // getrlimit
        self.a.syscall();
        self.a.ld(RCX, RSP, 0);
        self.a.addi(RSP, 16);
        let ok = self.a.new_label();
        let small = self.a.new_label();
        self.a.test(RAX, RAX);
        self.a.jcc(JNE, small);
        self.a.movi(RDX, 1 << 30);
        self.a.cmp(RCX, RDX);
        self.a.jcc(JBE, ok);
        self.a.mov(RCX, RDX);
        self.a.jmp(ok);
        self.a.bind(small);
        self.a.movi(RCX, 8 << 20);
        self.a.bind(ok);
        self.a.subi(RCX, 256 << 10);
        self.a.mov(RAX, RBX);
        self.a.sub(RAX, RCX);
        self.a.st(R15, M_STACK_LIMIT, RAX);
        self.a.mov_data(RAX, 0);
        self.a.st(R15, M_DATA, RAX);
        self.a.raw(&[0x48, 0xB9]); // mov rcx, imm64 (طول بخش داده؛ در پایان پر می‌شود)
        self.data_end_patch = self.a.code.len();
        self.a.raw(&[0; 8]);
        self.a.add(RAX, RCX);
        self.a.st(R15, M_DATA_END, RAX);
    }

    /// rax = صفحه‌ی تازه (۶۴ کیلوبایت)؛ r8، r9 خراب می‌شوند
    fn new_pages(&mut self, count: u8) {
        // count در rsi (تعداد صفحه)؛ خروجی rax
        let _ = count;
        self.a.ld(RAX, R15, M_TOP);
        self.a.mov(R8, RSI);
        self.a.shli(R8, 16);
        self.a.add(R8, RAX);
        self.a.ld(R9, R15, M_END);
        self.a.cmp(R8, R9);
        let oom = self.rt.oom;
        self.a.jcc(JA, oom);
        self.a.st(R15, M_TOP, R8);
    }

    pub(super) fn gen_alloc_gc(&mut self) {
        let alloc = self.rt.alloc;
        let gc = self.a.new_label();
        let large = self.a.new_label();

        // ---- alloc: rdi = بایت -> rax = بلوک صفرشده ----
        self.a.bind(alloc);
        self.a.cmpi(RDI, 32768);
        self.a.jcc(JA, large);
        self.a.movi(RCX, 4);
        self.a.movi(RDX, 16);
        let cl = self.a.new_label();
        let have = self.a.new_label();
        self.a.bind(cl);
        self.a.cmp(RDX, RDI);
        self.a.jcc(JAE, have);
        self.a.shli(RDX, 1);
        self.a.addi(RCX, 1);
        self.a.jmp(cl);
        self.a.bind(have);
        let nogc = self.a.new_label();
        self.a.ld(RAX, R15, M_SINCE);
        self.a.add(RAX, RDX);
        self.a.st(R15, M_SINCE, RAX);
        self.a.ld(R8, R15, M_THRESH);
        self.a.cmp(RAX, R8);
        self.a.jcc(JBE, nogc);
        self.a.push(RDI);
        self.a.call(gc);
        self.a.pop(RDI);
        self.a.bind(nogc);
        // r8 = نشانی سر فهرست آزاد این کلاس
        self.a.lea(R8, R15, M_HEADS);
        self.a.leax(R8, R8, RCX, 0);
        self.a.ld(RAX, R8, 0);
        let pop = self.a.new_label();
        self.a.test(RAX, RAX);
        self.a.jcc(JNE, pop);
        // صفحه‌ی تازه برای این کلاس و بریدن آن به بلوک‌ها
        self.a.push(RCX);
        self.a.push(RDX);
        self.a.push(R8);
        self.a.movi(RSI, 1);
        self.new_pages(1);
        self.a.pop(R8);
        self.a.pop(RDX);
        self.a.pop(RCX);
        // جدول صفحه: کلاس
        self.a.mov(R9, RAX);
        self.a.ld(R10, R15, M_START);
        self.a.sub(R9, R10);
        self.a.shri(R9, 16);
        self.a.leax(R10, R15, R9, M_PT);
        self.a.st(R10, 0, RCX);
        self.a.mov(R9, RAX);
        self.a.movi(R10, PAGE);
        self.a.add(R9, R10);
        self.a.sub(R9, RDX);
        self.a.xor(R10, R10);
        let carve = self.a.new_label();
        let carved = self.a.new_label();
        self.a.bind(carve);
        self.a.st(R9, 0, R10);
        self.a.mov(R10, R9);
        self.a.cmp(R9, RAX);
        self.a.jcc(JE, carved);
        self.a.sub(R9, RDX);
        self.a.jmp(carve);
        self.a.bind(carved);
        self.a.mov(RAX, R10);
        self.a.bind(pop);
        self.a.ld(R9, RAX, 0);
        self.a.st(R8, 0, R9);
        // صفر کردن بلوک
        self.a.mov(R9, RAX);
        self.a.mov(RDI, RAX);
        self.a.mov(RCX, RDX);
        self.a.shri(RCX, 3);
        self.a.xor(RAX, RAX);
        self.a.raw(&[0xF3, 0x48, 0xAB]); // rep stosq
        self.a.mov(RAX, R9);
        self.a.ret();

        // ---- بلوک بزرگ: چند صفحه‌ی پشت‌سرهم ----
        self.a.bind(large);
        self.a.mov(RSI, RDI);
        self.a.addi(RSI, (PAGE - 1) as i32);
        self.a.shri(RSI, 16); // تعداد صفحه
        let nogc = self.a.new_label();
        self.a.mov(RDX, RSI);
        self.a.shli(RDX, 16);
        self.a.ld(RAX, R15, M_SINCE);
        self.a.add(RAX, RDX);
        self.a.st(R15, M_SINCE, RAX);
        self.a.ld(R8, R15, M_THRESH);
        self.a.cmp(RAX, R8);
        self.a.jcc(JBE, nogc);
        self.a.push(RDI);
        self.a.call(gc);
        self.a.pop(RDI);
        self.a.bind(nogc);
        // اولین بازه‌ی آزاد که جا دارد: rcx = نشانی اشاره‌گر قبلی، rax = بازه
        let lp = self.a.new_label();
        let fresh = self.a.new_label();
        let found = self.a.new_label();
        let exact = self.a.new_label();
        let mapped = self.a.new_label();
        self.a.lea(RCX, R15, M_LARGE);
        self.a.bind(lp);
        self.a.ld(RAX, RCX, 0);
        self.a.test(RAX, RAX);
        self.a.jcc(JE, fresh);
        self.a.ld(RDX, RAX, 8);
        self.a.cmp(RDX, RSI);
        self.a.jcc(JAE, found);
        self.a.mov(RCX, RAX);
        self.a.jmp(lp);
        self.a.bind(found);
        self.a.cmp(RDX, RSI);
        self.a.jcc(JE, exact);
        // جدا کردن باقی‌مانده
        self.a.mov(R8, RSI);
        self.a.shli(R8, 16);
        self.a.add(R8, RAX);
        self.a.ld(R9, RAX, 0);
        self.a.st(R8, 0, R9);
        self.a.sub(RDX, RSI);
        self.a.st(R8, 8, RDX);
        self.a.st(RCX, 0, R8);
        let zero = self.a.new_label();
        self.a.jmp(zero);
        self.a.bind(exact);
        self.a.ld(R9, RAX, 0);
        self.a.st(RCX, 0, R9);
        self.a.bind(zero);
        // صفر کردن بازه‌ی بازیافتی
        self.a.push(RAX);
        self.a.push(RSI);
        self.a.mov(RDI, RAX);
        self.a.mov(RCX, RSI);
        self.a.shli(RCX, 13);
        self.a.xor(RAX, RAX);
        self.a.raw(&[0xF3, 0x48, 0xAB]); // rep stosq
        self.a.pop(RSI);
        self.a.pop(RAX);
        self.a.jmp(mapped);
        self.a.bind(fresh);
        self.new_pages(0);
        self.a.bind(mapped);
        // جدول صفحه: آغاز = 16 | (تعداد << 8)، ادامه = 17 | (صفحه‌ی آغاز << 8)
        self.a.mov(R9, RAX);
        self.a.ld(R10, R15, M_START);
        self.a.sub(R9, R10);
        self.a.shri(R9, 16);
        self.a.mov(R10, RSI);
        self.a.shli(R10, 8);
        self.a.addi(R10, 16);
        self.a.leax(R11, R15, R9, M_PT);
        self.a.st(R11, 0, R10);
        self.a.mov(R10, R9);
        self.a.shli(R10, 8);
        self.a.addi(R10, 17);
        self.a.movi(RCX, 1);
        let fill = self.a.new_label();
        let filled = self.a.new_label();
        self.a.bind(fill);
        self.a.cmp(RCX, RSI);
        self.a.jcc(JAE, filled);
        self.a.stx(R11, RCX, 0, R10);
        self.a.addi(RCX, 1);
        self.a.jmp(fill);
        self.a.bind(filled);
        self.a.ret();

        // ---- scan: rdi = آغاز، rsi = پایان؛ هر کلمه که به بلوکی از heap اشاره کند آن را علامت می‌زند ----
        let scan = self.a.new_label();
        self.a.bind(scan);
        let sl = self.a.new_label();
        let sdone = self.a.new_label();
        let lpage = self.a.new_label();
        let lstart = self.a.new_label();
        let mark = self.a.new_label();
        self.a.bind(sl);
        self.a.cmp(RDI, RSI);
        self.a.jcc(JAE, sdone);
        self.a.ld(RAX, RDI, 0);
        self.a.addi(RDI, 8);
        self.a.ld(R8, R15, M_START);
        self.a.cmp(RAX, R8);
        self.a.jcc(JB, sl);
        self.a.ld(R9, R15, M_TOP);
        self.a.cmp(RAX, R9);
        self.a.jcc(JAE, sl);
        self.a.mov(R11, RAX);
        self.a.sub(R11, R8);
        self.a.shri(R11, 16); // شماره‌ی صفحه
        self.a.ldx(RDX, R15, R11, M_PT);
        self.a.test(RDX, RDX);
        self.a.jcc(JE, sl);
        self.a.mov(R10, RDX);
        self.a.andi(R10, 0xFF);
        self.a.cmpi(R10, 16);
        self.a.jcc(JAE, lpage);
        // صفحه‌ی کوچک: آغاز بلوک = نشانی با پاک کردن بیت‌های زیر اندازه
        self.a.mov(RCX, R10);
        self.a.movi(R10, -1);
        self.a.shl_cl(R10);
        self.a.and(RAX, R10);
        self.a.jmp(mark);
        self.a.bind(lpage);
        self.a.cmpi(R10, 17);
        self.a.jcc(JNE, lstart);
        self.a.shri(RDX, 8);
        self.a.mov(R11, RDX);
        self.a.bind(lstart);
        self.a.mov(RAX, R11);
        self.a.shli(RAX, 16);
        self.a.add(RAX, R8);
        self.a.bind(mark);
        self.a.mov(RCX, RAX);
        self.a.sub(RCX, R8);
        self.a.shri(RCX, 4);
        self.a.ld(R9, R15, M_MARKS);
        self.a.add(R9, RCX);
        self.a.ldb(R10, R9, 0);
        self.a.test(R10, R10);
        self.a.jcc(JNE, sl);
        self.a.movi(R10, 1);
        self.a.stb(R9, 0, R10);
        self.a.ld(R9, R15, M_MS_TOP);
        self.a.st(R9, 0, RAX);
        self.a.addi(R9, 8);
        self.a.st(R15, M_MS_TOP, R9);
        self.a.jmp(sl);
        self.a.bind(sdone);
        self.a.ret();

        // ---- gc ----
        self.a.bind(gc);
        let saved = [RAX, RBX, RCX, RDX, RSI, RDI, RBP, R8, R9, R10, R11, R12, R13, R14];
        for r in saved {
            self.a.push(r);
        }
        // ریشه‌ها: پشته (با ثبات‌های ذخیره‌شده) و بخش داده
        self.a.mov(RDI, RSP);
        self.a.ld(RSI, R15, M_STACK);
        self.a.call(scan);
        self.a.ld(RDI, R15, M_DATA);
        self.a.ld(RSI, R15, M_DATA_END);
        self.a.call(scan);
        // پیمایش بلوک‌های علامت‌خورده
        let drain = self.a.new_label();
        let drained = self.a.new_label();
        let big = self.a.new_label();
        let sized = self.a.new_label();
        self.a.bind(drain);
        self.a.ld(RAX, R15, M_MS_TOP);
        self.a.ld(RCX, R15, M_MS_BASE);
        self.a.cmp(RAX, RCX);
        self.a.jcc(JE, drained);
        self.a.subi(RAX, 8);
        self.a.st(R15, M_MS_TOP, RAX);
        self.a.ld(RDI, RAX, 0);
        self.a.mov(R11, RDI);
        self.a.ld(R8, R15, M_START);
        self.a.sub(R11, R8);
        self.a.shri(R11, 16);
        self.a.ldx(RDX, R15, R11, M_PT);
        self.a.mov(RCX, RDX);
        self.a.andi(RCX, 0xFF);
        self.a.cmpi(RCX, 16);
        self.a.jcc(JAE, big);
        self.a.movi(RSI, 1);
        self.a.shl_cl(RSI);
        self.a.jmp(sized);
        self.a.bind(big);
        self.a.mov(RSI, RDX);
        self.a.shri(RSI, 8);
        self.a.shli(RSI, 16);
        self.a.bind(sized);
        self.a.add(RSI, RDI);
        self.a.call(scan);
        self.a.jmp(drain);
        self.a.bind(drained);

        // ---- sweep: فهرست‌های آزاد از نو؛ علامت‌ها پاک می‌شوند ----
        self.a.movi(RCX, 4);
        let clr = self.a.new_label();
        let clrd = self.a.new_label();
        self.a.bind(clr);
        self.a.cmpi(RCX, 16);
        self.a.jcc(JAE, clrd);
        self.a.xor(RAX, RAX);
        self.a.lea(RDX, R15, M_HEADS);
        self.a.stx(RDX, RCX, 0, RAX);
        self.a.addi(RCX, 1);
        self.a.jmp(clr);
        self.a.bind(clrd);
        self.a.xor(R12, R12); // بایت‌های زنده
        self.a.xor(R13, R13); // شماره‌ی صفحه
        self.a.ld(RBX, R15, M_TOP);
        self.a.ld(RAX, R15, M_START);
        self.a.sub(RBX, RAX);
        self.a.shri(RBX, 16); // تعداد صفحه
        let ploop = self.a.new_label();
        let pnext = self.a.new_label();
        let pdone = self.a.new_label();
        let lspan = self.a.new_label();
        self.a.bind(ploop);
        self.a.cmp(R13, RBX);
        self.a.jcc(JAE, pdone);
        self.a.ldx(RDX, R15, R13, M_PT);
        self.a.test(RDX, RDX);
        self.a.jcc(JE, pnext);
        self.a.mov(R10, RDX);
        self.a.andi(R10, 0xFF);
        self.a.cmpi(R10, 16);
        self.a.jcc(JE, lspan);
        self.a.jcc(JA, pnext);
        // صفحه‌ی کوچک: r8 = بلوک، r9 = اندازه، r11 = نشانی سر فهرست، rsi = انتهای صفحه
        self.a.ld(R8, R15, M_START);
        self.a.mov(RAX, R13);
        self.a.shli(RAX, 16);
        self.a.add(R8, RAX);
        self.a.mov(RSI, R8);
        self.a.movi(RAX, PAGE);
        self.a.add(RSI, RAX);
        self.a.mov(RCX, R10);
        self.a.movi(R9, 1);
        self.a.shl_cl(R9);
        self.a.lea(R11, R15, M_HEADS);
        self.a.leax(R11, R11, R10, 0);
        let bl = self.a.new_label();
        let bfree = self.a.new_label();
        let bnext = self.a.new_label();
        self.a.bind(bl);
        self.a.cmp(R8, RSI);
        self.a.jcc(JAE, pnext);
        self.a.mov(RCX, R8);
        self.a.ld(RAX, R15, M_START);
        self.a.sub(RCX, RAX);
        self.a.shri(RCX, 4);
        self.a.ld(RDI, R15, M_MARKS);
        self.a.add(RDI, RCX);
        self.a.ldb(RAX, RDI, 0);
        self.a.test(RAX, RAX);
        self.a.jcc(JE, bfree);
        self.a.xor(RAX, RAX);
        self.a.stb(RDI, 0, RAX);
        self.a.add(R12, R9);
        self.a.jmp(bnext);
        self.a.bind(bfree);
        self.a.ld(RAX, R11, 0);
        self.a.st(R8, 0, RAX);
        self.a.st(R11, 0, R8);
        self.a.bind(bnext);
        self.a.add(R8, R9);
        self.a.jmp(bl);
        // بازه‌ی بزرگ
        self.a.bind(lspan);
        self.a.mov(R9, RDX);
        self.a.shri(R9, 8); // تعداد صفحه
        self.a.ld(R8, R15, M_START);
        self.a.mov(RAX, R13);
        self.a.shli(RAX, 16);
        self.a.add(R8, RAX);
        self.a.mov(RCX, RAX);
        self.a.shri(RCX, 4);
        self.a.ld(RDI, R15, M_MARKS);
        self.a.add(RDI, RCX);
        self.a.ldb(RAX, RDI, 0);
        let lfree = self.a.new_label();
        self.a.test(RAX, RAX);
        self.a.jcc(JE, lfree);
        self.a.xor(RAX, RAX);
        self.a.stb(RDI, 0, RAX);
        self.a.mov(RAX, R9);
        self.a.shli(RAX, 16);
        self.a.add(R12, RAX);
        self.a.jmp(pnext);
        self.a.bind(lfree);
        // صفحه‌های بازه بی‌استفاده می‌شوند و بازه به فهرست بازه‌های آزاد می‌رود
        self.a.xor(RCX, RCX);
        self.a.leax(R11, R15, R13, M_PT);
        let zl = self.a.new_label();
        let zd = self.a.new_label();
        self.a.xor(RAX, RAX);
        self.a.bind(zl);
        self.a.cmp(RCX, R9);
        self.a.jcc(JAE, zd);
        self.a.stx(R11, RCX, 0, RAX);
        self.a.addi(RCX, 1);
        self.a.jmp(zl);
        self.a.bind(zd);
        self.a.ld(RAX, R15, M_LARGE);
        self.a.st(R8, 0, RAX);
        self.a.st(R8, 8, R9);
        self.a.st(R15, M_LARGE, R8);
        self.a.bind(pnext);
        self.a.addi(R13, 1);
        self.a.jmp(ploop);
        self.a.bind(pdone);
        // آستانه‌ی بعدی = بیشینه‌ی (۶۴ مگابایت، حجم زنده)
        let keep = self.a.new_label();
        self.a.movi(RAX, MIN_THRESH);
        self.a.cmp(R12, RAX);
        self.a.jcc(JBE, keep);
        self.a.mov(RAX, R12);
        self.a.bind(keep);
        self.a.st(R15, M_THRESH, RAX);
        self.a.xor(RAX, RAX);
        self.a.st(R15, M_SINCE, RAX);
        for r in saved.iter().rev() {
            self.a.pop(*r);
        }
        self.a.ret();
    }
}
