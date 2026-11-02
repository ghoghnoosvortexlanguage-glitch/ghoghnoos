// زبان ققنوس — مجوز ققنوس (LICENSE). روال‌های زمان اجرای backend بومی، نوشته‌شده مستقیم با کد ماشین.
// قرارداد: آرگومان‌ها در rdi، rsi، rdx (یا rax/rcx برای روال‌های رشته‌ی قدیمی)، نتیجه در rax.
// هر روال ممکن است rax، rcx، rdx، rsi، rdi و r8 تا r11 را خراب کند. r15 نشانی فراداده‌ی حافظه است (gc.rs).

use super::*;

impl Gen {
    pub(super) fn rt_labels(&mut self) {
        let mut l = || self.a.new_label();
        let rt = Rt {
            print_int: l(),
            print_str: l(),
            print_bool: l(),
            newline: l(),
            space: l(),
            fail: l(),
            oom: l(),
            str_concat: l(),
            str_eq: l(),
            str_cmp: l(),
            int_to_str: l(),
            bool_str: l(),
            alloc: l(),
            obj_new: l(),
            obj_copy: l(),
            seq_new: l(),
            seq_copy: l(),
            seq_reserve: l(),
            seq_insert: l(),
            seq_remove: l(),
            map_find: l(),
            map_slot: l(),
            map_flush: l(),
            map_flush_any: l(),
            drop: l(),
            drop_vals: l(),
            sb_new: l(),
            sb_add: l(),
            sb_byte: l(),
            str_from: l(),
            write_err: l(),
            exit: l(),
        };
        self.rt = rt;
    }

    /// طول گام (۱ برای فهرست، ۲ برای Map) از پرچم‌های [base+8] در `dst`
    fn stride(&mut self, dst: u8, base: u8) {
        self.a.ld(dst, base, 8);
        self.a.shri(dst, 2);
        self.a.andi(dst, 1);
        self.a.addi(dst, 1);
    }

    pub(super) fn gen_runtime(&mut self) {
        let rt = std::mem::take(&mut self.rt);

        // ---- exit: rdi = کد ----
        self.a.bind(rt.exit);
        self.a.movi(RAX, 60);
        self.a.syscall();

        // ---- obj_new: rdi = n، rsi = mask -> rax = [1][mask][n][0...] ----
        self.a.bind(rt.obj_new);
        self.a.push(RDI);
        self.a.push(RSI);
        self.a.shli(RDI, 3);
        self.a.addi(RDI, 24);
        self.a.call(rt.alloc);
        self.a.pop(RSI);
        self.a.pop(RDI);
        self.a.movi(RCX, 1);
        self.a.st(RAX, 0, RCX);
        self.a.st(RAX, 8, RSI);
        self.a.st(RAX, 16, RDI);
        self.a.ret();

        // ---- obj_copy: rdi = شیء -> rax = کپی با rc=1؛ rc فرزندان شیء +1 ----
        self.a.bind(rt.obj_copy);
        self.a.push(RDI);
        self.a.ld(RSI, RDI, 8);
        self.a.ld(RDI, RDI, 16);
        self.a.call(rt.obj_new);
        self.a.pop(RSI);
        self.a.ld(RDX, RAX, 16); // n
        self.a.ld(R8, RAX, 8); // mask
        self.a.xor(R9, R9);
        let lp = self.a.new_label();
        let next = self.a.new_label();
        let done = self.a.new_label();
        self.a.bind(lp);
        self.a.cmp(R9, RDX);
        self.a.jcc(JAE, done);
        self.a.ldx(R10, RSI, R9, 24);
        self.a.stx(RAX, R9, 24, R10);
        self.a.mov(R11, R8);
        self.a.mov(RCX, R9);
        self.a.shr_cl(R11);
        self.a.andi(R11, 1);
        self.a.jcc(JE, next);
        self.a.test(R10, R10);
        self.a.jcc(JE, next);
        self.a.incm(R10, 0);
        self.a.bind(next);
        self.a.addi(R9, 1);
        self.a.jmp(lp);
        self.a.bind(done);
        self.a.ret();

        // ---- seq_new: rdi = ظرفیت، rsi = پرچم‌ها -> rax = [1][flags][0][cap][buf] ----
        self.a.bind(rt.seq_new);
        self.a.push(RDI);
        self.a.push(RSI);
        self.a.movi(RDI, 48);
        self.a.call(rt.alloc);
        self.a.push(RAX);
        // طول گام از پرچم‌های روی پشته (سرآیند هنوز خالی است)
        self.a.ld(RCX, RSP, 8);
        self.a.shri(RCX, 2);
        self.a.andi(RCX, 1);
        self.a.addi(RCX, 1);
        self.a.ld(RDI, RSP, 16);
        self.a.imul(RDI, RCX);
        self.a.shli(RDI, 3);
        self.a.call(rt.alloc);
        self.a.pop(RDX);
        self.a.pop(RSI);
        self.a.pop(RDI);
        self.a.st(RDX, 32, RAX);
        self.a.movi(RCX, 1);
        self.a.st(RDX, 0, RCX);
        self.a.movi(RCX, i64::MIN);
        self.a.or(RSI, RCX);
        self.a.st(RDX, 8, RSI);
        self.a.st(RDX, 24, RDI);
        self.a.mov(RAX, RDX);
        self.a.ret();

        // ---- map_flush_any: rdi = فهرست یا Map -> rax = همان (Map ادغام‌شده) ----
        self.a.bind(rt.map_flush_any);
        self.a.ld(RCX, RDI, 8);
        self.a.andi(RCX, 4);
        let is_map = self.a.new_label();
        self.a.jcc(JNE, is_map);
        self.a.mov(RAX, RDI);
        self.a.ret();
        self.a.bind(is_map);
        self.a.jmp(rt.map_flush);

        // ---- seq_copy: rdi = فهرست/Map -> rax = کپی با rc=1 ----
        self.a.bind(rt.seq_copy);
        self.a.call(rt.map_flush_any);
        self.a.mov(RDI, RAX);
        self.a.push(RDI);
        self.a.ld(RSI, RDI, 8);
        self.a.ld(RDI, RDI, 16);
        let big = self.a.new_label();
        self.a.cmpi(RDI, 4);
        self.a.jcc(JAE, big);
        self.a.movi(RDI, 4);
        self.a.bind(big);
        self.a.call(rt.seq_new);
        self.a.pop(RSI);
        self.a.ld(RCX, RSI, 16);
        self.a.st(RAX, 16, RCX);
        self.a.ld(R8, RSI, 8); // پرچم‌ها
        self.stride(R9, RSI);
        self.a.imul(RCX, R9); // تعداد کلمه
        self.a.ld(R10, RSI, 32);
        self.a.ld(R11, RAX, 32);
        self.a.xor(RDX, RDX);
        let lp = self.a.new_label();
        let next = self.a.new_label();
        let chk = self.a.new_label();
        let done = self.a.new_label();
        self.a.bind(lp);
        self.a.cmp(RDX, RCX);
        self.a.jcc(JAE, done);
        self.a.ldx(RDI, R10, RDX, 0);
        self.a.stx(R11, RDX, 0, RDI);
        self.a.mov(RSI, R8);
        self.a.andi(RSI, 1);
        self.a.jcc(JE, next);
        self.a.cmpi(R9, 2);
        self.a.jcc(JNE, chk);
        self.a.mov(RSI, RDX);
        self.a.andi(RSI, 1);
        self.a.jcc(JE, next); // کلید Map شیء نیست
        self.a.bind(chk);
        self.a.test(RDI, RDI);
        self.a.jcc(JE, next);
        self.a.incm(RDI, 0);
        self.a.bind(next);
        self.a.addi(RDX, 1);
        self.a.jmp(lp);
        self.a.bind(done);
        self.a.ret();

        // ---- seq_reserve: rdi = فهرست -> rax = همان، با جا برای یک عضو دیگر ----
        self.a.bind(rt.seq_reserve);
        self.a.mov(RAX, RDI);
        self.a.ld(RCX, RAX, 16);
        self.a.ld(RDX, RAX, 24);
        let grow = self.a.new_label();
        self.a.cmp(RCX, RDX);
        self.a.jcc(JAE, grow);
        self.a.ret();
        self.a.bind(grow);
        self.a.push(RAX);
        self.a.mov(RDI, RDX);
        self.a.shli(RDI, 1);
        let c4 = self.a.new_label();
        self.a.cmpi(RDI, 4);
        self.a.jcc(JAE, c4);
        self.a.movi(RDI, 4);
        self.a.bind(c4);
        self.a.push(RDI);
        self.stride(RCX, RAX);
        self.a.imul(RDI, RCX);
        self.a.shli(RDI, 3);
        self.a.call(rt.alloc);
        self.a.ld(RDX, RSP, 8);
        self.a.mov(RDI, RAX);
        self.a.ld(RSI, RDX, 32);
        self.a.ld(RCX, RDX, 16);
        self.stride(R8, RDX);
        self.a.imul(RCX, R8);
        self.a.rep_movsq();
        self.a.st(RDX, 32, RAX);
        self.a.pop(RDI);
        self.a.st(RDX, 24, RDI);
        self.a.pop(RAX);
        self.a.ret();

        // ---- seq_insert: rdi = فهرست، rsi = جایگاه -> rax = نشانی خانه‌ی باز‌شده؛ len++ ----
        self.a.bind(rt.seq_insert);
        self.a.push(RSI);
        self.a.call(rt.seq_reserve);
        self.a.pop(RSI);
        self.stride(R8, RAX);
        self.a.ld(RCX, RAX, 16);
        self.a.ld(R9, RAX, 32);
        self.a.mov(R10, RCX);
        self.a.imul(R10, R8);
        self.a.mov(R11, RSI);
        self.a.imul(R11, R8);
        let lp = self.a.new_label();
        let done = self.a.new_label();
        self.a.bind(lp);
        self.a.cmp(R10, R11);
        self.a.jcc(JBE, done);
        self.a.subi(R10, 1);
        self.a.ldx(RDX, R9, R10, 0);
        self.a.mov(RDI, R10);
        self.a.add(RDI, R8);
        self.a.stx(R9, RDI, 0, RDX);
        self.a.jmp(lp);
        self.a.bind(done);
        self.a.addi(RCX, 1);
        self.a.st(RAX, 16, RCX);
        self.a.leax(RAX, R9, R11, 0);
        self.a.ret();

        // ---- seq_remove: rdi = فهرست، rsi = جایگاه؛ len-- ----
        self.a.bind(rt.seq_remove);
        self.stride(R8, RDI);
        self.a.ld(RCX, RDI, 16);
        self.a.ld(R9, RDI, 32);
        self.a.mov(R10, RSI);
        self.a.imul(R10, R8);
        self.a.mov(R11, RCX);
        self.a.imul(R11, R8);
        self.a.sub(R11, R8);
        let lp = self.a.new_label();
        let done = self.a.new_label();
        self.a.bind(lp);
        self.a.cmp(R10, R11);
        self.a.jcc(JAE, done);
        self.a.mov(RDX, R10);
        self.a.add(RDX, R8);
        self.a.ldx(RDX, R9, RDX, 0);
        self.a.stx(R9, R10, 0, RDX);
        self.a.addi(R10, 1);
        self.a.jmp(lp);
        self.a.bind(done);
        self.a.subi(RCX, 1);
        self.a.st(RDI, 16, RCX);
        self.a.ret();

        // ---- Map دوسطحی: آرایه‌ی اصلی مرتب [buf] + بافر کوچک مرتب B در [map+40] (یک seq با گام ۲).
        // کلید تازه در B می‌نشیند؛ وقتی |B|² > |اصلی| ادغام از انتها و درجا انجام می‌شود (بی‌زباله).

        // bsearch: rdi = buf جفت‌ها، rsi = تعداد، rdx = کلید، rcx = پرچم‌ها -> rax = جایگاه، rdx = پیدا شد؟
        let bsearch = self.a.new_label();
        self.a.bind(bsearch);
        self.a.push(RBX);
        self.a.push(R12);
        self.a.push(R13);
        self.a.mov(RBX, RDI);
        self.a.mov(R12, RDX);
        self.a.xor(R13, R13);
        self.a.push(RCX); // [rsp+8] پرچم‌ها
        self.a.push(RSI); // [rsp] hi
        let lp = self.a.new_label();
        let intcmp = self.a.new_label();
        let have = self.a.new_label();
        let less = self.a.new_label();
        let greater = self.a.new_label();
        let found = self.a.new_label();
        let notfound = self.a.new_label();
        let golo = self.a.new_label();
        let out = self.a.new_label();
        self.a.bind(lp);
        self.a.ld(RAX, RSP, 0);
        self.a.cmp(R13, RAX);
        self.a.jcc(JAE, notfound);
        self.a.mov(RCX, R13);
        self.a.add(RCX, RAX);
        self.a.shri(RCX, 1);
        self.a.push(RCX);
        self.a.mov(RAX, RCX);
        self.a.shli(RAX, 4);
        self.a.add(RAX, RBX);
        self.a.ld(RAX, RAX, 0);
        self.a.ld(RDX, RSP, 16);
        self.a.andi(RDX, 2);
        self.a.jcc(JE, intcmp);
        self.a.mov(RCX, R12);
        self.a.call(rt.str_cmp);
        self.a.jmp(have);
        self.a.bind(intcmp);
        self.a.cmp(RAX, R12);
        self.a.jcc(JL, less);
        self.a.jcc(JG, greater);
        self.a.xor(RAX, RAX);
        self.a.jmp(have);
        self.a.bind(less);
        self.a.movi(RAX, -1);
        self.a.jmp(have);
        self.a.bind(greater);
        self.a.movi(RAX, 1);
        self.a.bind(have);
        self.a.pop(RCX);
        self.a.test(RAX, RAX);
        self.a.jcc(JE, found);
        self.a.jcc(JL, golo);
        self.a.st(RSP, 0, RCX);
        self.a.jmp(lp);
        self.a.bind(golo);
        self.a.mov(R13, RCX);
        self.a.addi(R13, 1);
        self.a.jmp(lp);
        self.a.bind(found);
        self.a.mov(RAX, RCX);
        self.a.movi(RDX, 1);
        self.a.jmp(out);
        self.a.bind(notfound);
        self.a.mov(RAX, R13);
        self.a.xor(RDX, RDX);
        self.a.bind(out);
        self.a.addi(RSP, 16);
        self.a.pop(R13);
        self.a.pop(R12);
        self.a.pop(RBX);
        self.a.ret();

        // map_flush: rdi = Map -> rax = همان Map با B ادغام‌شده (محتوای منطقی تغییر نمی‌کند)
        self.a.bind(rt.map_flush);
        self.a.push_rbp();
        self.a.mov_rbp_rsp();
        self.a.subi(RSP, 64);
        // [rbp-8] map، [rbp-16] i، [rbp-24] j، [rbp-32] k، [rbp-40] buf اصلی، [rbp-48] buf B، [rbp-56] B
        self.a.st(RBP, -8, RDI);
        let ret_map = self.a.new_label();
        self.a.ld(RCX, RDI, 40);
        self.a.test(RCX, RCX);
        self.a.jcc(JE, ret_map);
        self.a.st(RBP, -56, RCX);
        self.a.ld(RCX, RCX, 16); // blen
        self.a.test(RCX, RCX);
        self.a.jcc(JE, ret_map);
        // ظرفیت اصلی >= len + blen
        self.a.ld(RAX, RDI, 16);
        self.a.add(RAX, RCX);
        self.a.ld(RDX, RDI, 24);
        let havecap = self.a.new_label();
        self.a.cmp(RAX, RDX);
        self.a.jcc(JBE, havecap);
        self.a.shli(RDX, 1);
        let g = self.a.new_label();
        self.a.cmp(RDX, RAX);
        self.a.jcc(JAE, g);
        self.a.mov(RDX, RAX);
        self.a.bind(g);
        self.a.push(RDX);
        self.a.mov(RDI, RDX);
        self.a.shli(RDI, 4);
        self.a.call(rt.alloc);
        self.a.pop(RDX);
        self.a.ld(R9, RBP, -8);
        self.a.st(R9, 24, RDX);
        self.a.push(RAX);
        self.a.mov(RDI, RAX);
        self.a.ld(RSI, R9, 32);
        self.a.ld(RCX, R9, 16);
        self.a.shli(RCX, 1);
        self.a.rep_movsq();
        self.a.pop(RAX);
        self.a.st(R9, 32, RAX);
        self.a.bind(havecap);
        self.a.ld(RDI, RBP, -8);
        self.a.ld(R8, RDI, 16); // len
        self.a.ld(R10, RBP, -56);
        self.a.ld(R9, R10, 16); // blen
        self.a.ld(RAX, RDI, 32);
        self.a.st(RBP, -40, RAX);
        self.a.ld(RAX, R10, 32);
        self.a.st(RBP, -48, RAX);
        self.a.mov(RAX, R8);
        self.a.subi(RAX, 1);
        self.a.st(RBP, -16, RAX); // i
        self.a.mov(RAX, R9);
        self.a.subi(RAX, 1);
        self.a.st(RBP, -24, RAX); // j
        self.a.mov(RAX, R8);
        self.a.add(RAX, R9);
        self.a.subi(RAX, 1);
        self.a.st(RBP, -32, RAX); // k
        let mlp = self.a.new_label();
        let take_m = self.a.new_label();
        let take_b = self.a.new_label();
        let mdone = self.a.new_label();
        let icmp = self.a.new_label();
        let cmpd = self.a.new_label();
        self.a.bind(mlp);
        self.a.ld(RAX, RBP, -24);
        self.a.test(RAX, RAX);
        self.a.jcc(JS, mdone);
        self.a.ld(RCX, RBP, -16);
        self.a.test(RCX, RCX);
        self.a.jcc(JS, take_b);
        // کلید اصلی[i] در برابر کلید B[j]
        self.a.ld(RDX, RBP, -40);
        self.a.shli(RCX, 4);
        self.a.add(RCX, RDX);
        self.a.ld(RSI, RCX, 0);
        self.a.ld(RDX, RBP, -48);
        self.a.shli(RAX, 4);
        self.a.add(RAX, RDX);
        self.a.ld(RDI, RAX, 0);
        self.a.ld(RDX, RBP, -8);
        self.a.ld(RDX, RDX, 8);
        self.a.andi(RDX, 2);
        self.a.jcc(JE, icmp);
        self.a.mov(RAX, RSI);
        self.a.mov(RCX, RDI);
        self.a.call(rt.str_cmp);
        self.a.jmp(cmpd);
        self.a.bind(icmp);
        self.a.xor(RAX, RAX);
        self.a.cmp(RSI, RDI);
        self.a.jcc(JL, cmpd);
        self.a.movi(RAX, 1);
        self.a.bind(cmpd);
        self.a.cmpi(RAX, 0);
        self.a.jcc(JG, take_m);
        self.a.bind(take_b);
        self.a.ld(RAX, RBP, -24);
        self.a.ld(RDX, RBP, -48);
        self.a.shli(RAX, 4);
        self.a.add(RAX, RDX);
        let jdec = self.a.new_label();
        self.a.ld(RCX, RBP, -24);
        self.a.subi(RCX, 1);
        self.a.st(RBP, -24, RCX);
        self.a.jmp(jdec);
        self.a.bind(take_m);
        self.a.ld(RAX, RBP, -16);
        self.a.ld(RDX, RBP, -40);
        self.a.shli(RAX, 4);
        self.a.add(RAX, RDX);
        self.a.ld(RCX, RBP, -16);
        self.a.subi(RCX, 1);
        self.a.st(RBP, -16, RCX);
        self.a.bind(jdec);
        // اصلی[k] = جفت در rax
        self.a.ld(RDX, RBP, -32);
        self.a.ld(RCX, RBP, -40);
        self.a.shli(RDX, 4);
        self.a.add(RDX, RCX);
        self.a.ld(RCX, RAX, 0);
        self.a.st(RDX, 0, RCX);
        self.a.ld(RCX, RAX, 8);
        self.a.st(RDX, 8, RCX);
        self.a.ld(RCX, RBP, -32);
        self.a.subi(RCX, 1);
        self.a.st(RBP, -32, RCX);
        self.a.jmp(mlp);
        self.a.bind(mdone);
        self.a.ld(RDI, RBP, -8);
        self.a.ld(R10, RBP, -56);
        self.a.ld(RAX, RDI, 16);
        self.a.ld(RCX, R10, 16);
        self.a.add(RAX, RCX);
        self.a.st(RDI, 16, RAX);
        self.a.xor(RCX, RCX);
        self.a.st(R10, 16, RCX);
        self.a.bind(ret_map);
        self.a.ld(RAX, RBP, -8);
        self.a.mov_rsp_rbp();
        self.a.pop_rbp();
        self.a.ret();

        // map_find: rdi = Map، rsi = کلید -> rax = جایگاه در آرایه‌ی اصلی (پس از ادغام)، rdx = پیدا شد؟
        self.a.bind(rt.map_find);
        self.a.push(RSI);
        self.a.call(rt.map_flush);
        self.a.pop(RDX);
        self.a.ld(RDI, RAX, 32);
        self.a.ld(RSI, RAX, 16);
        self.a.ld(RCX, RAX, 8);
        self.a.call(bsearch);
        self.a.ret();

        // map_slot: rdi = Map، rsi = کلید، rdx = ساختن؟ -> rax = نشانی مقدار یا ۰
        self.a.bind(rt.map_slot);
        self.a.push_rbp();
        self.a.mov_rbp_rsp();
        self.a.subi(RSP, 48);
        // [rbp-8] map، [rbp-16] کلید، [rbp-24] ساختن، [rbp-32] جایگاه در اصلی
        self.a.st(RBP, -8, RDI);
        self.a.st(RBP, -16, RSI);
        self.a.st(RBP, -24, RDX);
        self.a.mov(RDX, RSI);
        self.a.ld(RCX, RDI, 8);
        self.a.ld(RSI, RDI, 16);
        self.a.ld(RDI, RDI, 32);
        self.a.call(bsearch);
        let in_main = self.a.new_label();
        let leave = self.a.new_label();
        self.a.test(RDX, RDX);
        self.a.jcc(JNE, in_main);
        self.a.st(RBP, -32, RAX);
        // در B؟
        let not_b = self.a.new_label();
        self.a.ld(RDI, RBP, -8);
        self.a.ld(RAX, RDI, 40);
        self.a.test(RAX, RAX);
        self.a.jcc(JE, not_b);
        self.a.ld(RCX, RDI, 8);
        self.a.ld(RDX, RBP, -16);
        self.a.ld(RSI, RAX, 16);
        self.a.ld(RDI, RAX, 32);
        self.a.call(bsearch);
        let in_b = self.a.new_label();
        self.a.test(RDX, RDX);
        self.a.jcc(JNE, in_b);
        self.a.st(RBP, -40, RAX);
        self.a.bind(not_b);
        let none = self.a.new_label();
        self.a.ld(RDX, RBP, -24);
        self.a.test(RDX, RDX);
        self.a.jcc(JE, none);
        // کلید بزرگ‌تر از همه و B خالی: افزودن به انتهای آرایه‌ی اصلی
        let to_b = self.a.new_label();
        self.a.ld(RDI, RBP, -8);
        self.a.ld(RAX, RDI, 40);
        self.a.test(RAX, RAX);
        let append = self.a.new_label();
        self.a.jcc(JE, append);
        self.a.ld(RAX, RAX, 16);
        self.a.test(RAX, RAX);
        self.a.jcc(JNE, to_b);
        self.a.bind(append);
        self.a.ld(RAX, RBP, -32);
        self.a.ld(RCX, RDI, 16);
        self.a.cmp(RAX, RCX);
        self.a.jcc(JNE, to_b);
        self.a.mov(RSI, RAX);
        self.a.call(rt.seq_insert);
        let store = self.a.new_label();
        self.a.jmp(store);
        // درج در B (ساختن B در اولین بار)
        self.a.bind(to_b);
        self.a.ld(RDI, RBP, -8);
        self.a.ld(RAX, RDI, 40);
        let has_b = self.a.new_label();
        self.a.test(RAX, RAX);
        self.a.jcc(JNE, has_b);
        self.a.ld(RSI, RDI, 8);
        self.a.movi(RDI, 16);
        self.a.call(rt.seq_new);
        self.a.ld(RDI, RBP, -8);
        self.a.st(RDI, 40, RAX);
        self.a.xor(RCX, RCX);
        self.a.st(RBP, -40, RCX);
        self.a.bind(has_b);
        self.a.mov(RDI, RAX);
        self.a.ld(RSI, RBP, -40);
        self.a.call(rt.seq_insert);
        self.a.ld(RCX, RBP, -16);
        self.a.st(RAX, 0, RCX);
        self.a.xor(RCX, RCX);
        self.a.st(RAX, 8, RCX);
        // اگر B بزرگ شد (blen > 32 و blen² > len): ادغام و جست‌وجوی دوباره
        let keep = self.a.new_label();
        self.a.ld(RDI, RBP, -8);
        self.a.ld(RCX, RDI, 40);
        self.a.ld(RCX, RCX, 16);
        self.a.cmpi(RCX, 32);
        self.a.jcc(JBE, keep);
        self.a.imul(RCX, RCX);
        self.a.ld(RDX, RDI, 16);
        self.a.cmp(RCX, RDX);
        self.a.jcc(JBE, keep);
        self.a.call(rt.map_flush);
        self.a.mov(RDI, RAX);
        self.a.ld(RSI, RBP, -16);
        self.a.xor(RDX, RDX);
        self.a.mov_rsp_rbp();
        self.a.pop_rbp();
        self.a.jmp(rt.map_slot);
        self.a.bind(keep);
        self.a.addi(RAX, 8);
        self.a.jmp(leave);
        self.a.bind(store);
        self.a.ld(RCX, RBP, -16);
        self.a.st(RAX, 0, RCX);
        self.a.xor(RCX, RCX);
        self.a.st(RAX, 8, RCX);
        self.a.addi(RAX, 8);
        self.a.jmp(leave);
        self.a.bind(in_b);
        self.a.ld(RDI, RBP, -8);
        self.a.ld(RDI, RDI, 40);
        self.a.ld(RDI, RDI, 32);
        self.a.shli(RAX, 4);
        self.a.add(RAX, RDI);
        self.a.addi(RAX, 8);
        self.a.jmp(leave);
        self.a.bind(in_main);
        self.a.ld(RDI, RBP, -8);
        self.a.ld(RDI, RDI, 32);
        self.a.shli(RAX, 4);
        self.a.add(RAX, RDI);
        self.a.addi(RAX, 8);
        self.a.jmp(leave);
        self.a.bind(none);
        self.a.xor(RAX, RAX);
        self.a.bind(leave);
        self.a.mov_rsp_rbp();
        self.a.pop_rbp();
        self.a.ret();

        // ---- str_cmp: rax = A، rcx = B -> rax = -1/0/1 (ترتیب بایتی، مثل مفسر) ----
        self.a.bind(rt.str_cmp);
        self.a.mov(RSI, RAX);
        self.a.mov(RDI, RCX);
        self.a.ld(RDX, RSI, 0);
        self.a.ld(R8, RDI, 0);
        self.a.mov(RCX, RDX);
        let m = self.a.new_label();
        let lens = self.a.new_label();
        let diff = self.a.new_label();
        let less = self.a.new_label();
        let greater = self.a.new_label();
        self.a.cmp(RCX, R8);
        self.a.jcc(JBE, m);
        self.a.mov(RCX, R8);
        self.a.bind(m);
        self.a.addi(RSI, 16);
        self.a.addi(RDI, 16);
        self.a.test(RCX, RCX);
        self.a.jcc(JE, lens);
        self.a.raw(&[0xF3, 0xA6]); // repe cmpsb
        self.a.jcc(JNE, diff);
        self.a.bind(lens);
        self.a.cmp(RDX, R8);
        self.a.jcc(JB, less);
        self.a.jcc(JA, greater);
        self.a.xor(RAX, RAX);
        self.a.ret();
        self.a.bind(diff);
        self.a.ldb(RAX, RSI, -1);
        self.a.ldb(RCX, RDI, -1);
        self.a.cmp(RAX, RCX);
        self.a.jcc(JB, less);
        self.a.bind(greater);
        self.a.movi(RAX, 1);
        self.a.ret();
        self.a.bind(less);
        self.a.movi(RAX, -1);
        self.a.ret();

        // ---- رشته‌ساز: رشته با ظرفیت در [ptr-8] ----
        // sb_new: rdi = ظرفیت -> rax
        self.a.bind(rt.sb_new);
        self.a.push(RDI);
        self.a.addi(RDI, 24);
        self.a.call(rt.alloc);
        self.a.pop(RDI);
        self.a.st(RAX, 0, RDI);
        self.a.addi(RAX, 8);
        self.a.ret();

        // sb_grow (درونی): rdi = sb، rsi = بایت اضافه -> rax = sb با جای کافی
        let sb_grow = self.a.new_label();
        self.a.bind(sb_grow);
        self.a.ld(RCX, RDI, 0);
        self.a.add(RCX, RSI);
        self.a.ld(RDX, RDI, -8);
        let grow = self.a.new_label();
        self.a.cmp(RCX, RDX);
        self.a.jcc(JA, grow);
        self.a.mov(RAX, RDI);
        self.a.ret();
        self.a.bind(grow);
        self.a.push(RDI);
        self.a.shli(RDX, 1);
        let g2 = self.a.new_label();
        self.a.cmp(RDX, RCX);
        self.a.jcc(JAE, g2);
        self.a.mov(RDX, RCX);
        self.a.bind(g2);
        self.a.mov(RDI, RDX);
        self.a.call(rt.sb_new);
        self.a.pop(RSI);
        self.a.ld(RCX, RSI, 0);
        self.a.st(RAX, 0, RCX);
        self.a.ld(RDX, RSI, 8);
        self.a.st(RAX, 8, RDX);
        self.a.lea(RDI, RAX, 16);
        self.a.addi(RSI, 16);
        self.a.rep_movsb();
        self.a.ret();

        // sb_add: rdi = sb، rsi = رشته -> rax = sb
        self.a.bind(rt.sb_add);
        self.a.push(RSI);
        self.a.ld(RSI, RSI, 0);
        self.a.call(sb_grow);
        self.a.pop(RSI);
        self.a.ld(RCX, RSI, 0);
        self.a.ld(RDX, RAX, 0);
        self.a.lea(RDI, RAX, 16);
        self.a.add(RDI, RDX);
        self.a.add(RDX, RCX);
        self.a.st(RAX, 0, RDX);
        self.a.ld(RDX, RAX, 8);
        self.a.ld(R8, RSI, 8);
        self.a.add(RDX, R8);
        self.a.st(RAX, 8, RDX);
        self.a.addi(RSI, 16);
        self.a.rep_movsb();
        self.a.ret();

        // sb_byte: rdi = sb، rsi = بایت -> rax = sb
        self.a.bind(rt.sb_byte);
        self.a.push(RSI);
        self.a.movi(RSI, 1);
        self.a.call(sb_grow);
        self.a.pop(RSI);
        self.a.ld(RDX, RAX, 0);
        self.a.mov(RCX, RAX);
        self.a.add(RCX, RDX);
        self.a.stb(RCX, 16, RSI);
        self.a.addi(RDX, 1);
        self.a.st(RAX, 0, RDX);
        self.a.mov(RCX, RSI);
        self.a.andi(RCX, 0xC0);
        self.a.cmpi(RCX, 0x80);
        let skip = self.a.new_label();
        self.a.jcc(JE, skip);
        self.a.ld(RDX, RAX, 8);
        self.a.addi(RDX, 1);
        self.a.st(RAX, 8, RDX);
        self.a.bind(skip);
        self.a.ret();

        // ---- str_from: rdi = نشانی بایت‌ها، rsi = تعداد -> rax = رشته‌ی تازه (با شمردن نویسه‌ها) ----
        self.a.bind(rt.str_from);
        self.a.push(RDI);
        self.a.push(RSI);
        self.a.mov(RDI, RSI);
        self.a.addi(RDI, 16);
        self.a.call(rt.alloc);
        self.a.pop(RCX);
        self.a.pop(RSI);
        self.a.st(RAX, 0, RCX);
        self.a.xor(R8, R8);
        self.a.xor(R9, R9);
        let lp = self.a.new_label();
        let nx = self.a.new_label();
        let done = self.a.new_label();
        self.a.bind(lp);
        self.a.cmp(R9, RCX);
        self.a.jcc(JAE, done);
        self.a.mov(RDX, RSI);
        self.a.add(RDX, R9);
        self.a.ldb(RDX, RDX, 0);
        self.a.mov(RDI, RAX);
        self.a.add(RDI, R9);
        self.a.stb(RDI, 16, RDX);
        self.a.mov(R10, RDX);
        self.a.andi(R10, 0xC0);
        self.a.cmpi(R10, 0x80);
        self.a.jcc(JE, nx);
        self.a.addi(R8, 1);
        self.a.bind(nx);
        self.a.addi(R9, 1);
        self.a.jmp(lp);
        self.a.bind(done);
        self.a.st(RAX, 8, R8);
        self.a.ret();

        // ---- write_err: rax = رشته -> stderr ----
        self.a.bind(rt.write_err);
        self.a.ld(RDX, RAX, 0);
        self.a.lea(RSI, RAX, 16);
        self.a.movi(RAX, 1);
        self.a.movi(RDI, 2);
        self.a.syscall();
        self.a.ret();

        self.gen_drop(&rt);
        self.rt = rt;
        self.gen_alloc_gc();
        self.gen_old_runtime();
    }

    /// drop: rdi = شیء (یا ۰). یک ارجاع کم می‌شود؛ اگر به صفر برسد ارجاع‌های فرزندان هم کم می‌شوند (حافظه را GC پس می‌گیرد).
    /// rbx، r12، r13 حفظ می‌شوند؛ بقیه‌ی ثبات‌های فرار خراب می‌شوند.
    fn gen_drop(&mut self, rt: &Rt) {
        let dv = rt.drop_vals;
        let ret0 = self.a.new_label();
        self.a.bind(rt.drop);
        self.a.test(RDI, RDI);
        self.a.jcc(JE, ret0);
        self.a.ld(RAX, RDI, 0);
        self.a.subi(RAX, 1);
        self.a.st(RDI, 0, RAX);
        self.a.test(RAX, RAX);
        self.a.jcc(JNE, ret0);
        self.a.push(RBX);
        self.a.push(R12);
        self.a.push(R13);
        self.a.mov(RBX, RDI);
        let seq = self.a.new_label();
        let done = self.a.new_label();
        self.a.ld(RAX, RBX, 8);
        self.a.test(RAX, RAX);
        self.a.jcc(JS, seq);
        // شیء: کلمه‌هایی که mask آن‌ها را شیء می‌داند
        self.a.ld(R12, RBX, 16);
        self.a.xor(R13, R13);
        let ol = self.a.new_label();
        let on = self.a.new_label();
        self.a.bind(ol);
        self.a.cmp(R13, R12);
        self.a.jcc(JAE, done);
        self.a.ld(RAX, RBX, 8);
        self.a.mov(RCX, R13);
        self.a.shr_cl(RAX);
        self.a.andi(RAX, 1);
        self.a.jcc(JE, on);
        self.a.ldx(RDI, RBX, R13, 24);
        self.a.call(rt.drop);
        self.a.bind(on);
        self.a.addi(R13, 1);
        self.a.jmp(ol);
        // فهرست/Map: مقدارها (اگر شیء‌اند)، و بافر B ی Map
        self.a.bind(seq);
        self.a.mov(RDI, RBX);
        self.a.call(dv);
        self.a.ld(RAX, RBX, 8);
        self.a.andi(RAX, 4);
        self.a.jcc(JE, done);
        self.a.ld(RDI, RBX, 40);
        self.a.test(RDI, RDI);
        self.a.jcc(JE, done);
        self.a.call(dv);
        self.a.bind(done);
        self.a.pop(R13);
        self.a.pop(R12);
        self.a.pop(RBX);
        self.a.bind(ret0);
        self.a.ret();

        // dv: rdi = فهرست/Map؛ drop روی همه‌ی مقدارها اگر پرچم «عضو شیء است» دارد
        self.a.bind(dv);
        self.a.ld(RAX, RDI, 8);
        self.a.andi(RAX, 1);
        let dvr = self.a.new_label();
        self.a.jcc(JE, dvr);
        self.a.push(RBX);
        self.a.push(R12);
        self.a.push(R13);
        self.a.mov(RBX, RDI);
        self.a.xor(R13, R13);
        let vl = self.a.new_label();
        let vd = self.a.new_label();
        self.a.bind(vl);
        self.a.ld(RAX, RBX, 16);
        self.a.cmp(R13, RAX);
        self.a.jcc(JAE, vd);
        self.a.ld(RDX, RBX, 32);
        self.stride(R8, RBX);
        self.a.mov(RAX, R13);
        self.a.imul(RAX, R8);
        self.a.add(RAX, R8);
        self.a.subi(RAX, 1);
        self.a.ldx(RDI, RDX, RAX, 0);
        self.a.call(rt.drop);
        self.a.addi(R13, 1);
        self.a.jmp(vl);
        self.a.bind(vd);
        self.a.pop(R13);
        self.a.pop(R12);
        self.a.pop(RBX);
        self.a.bind(dvr);
        self.a.ret();
    }

    /// روال‌های مرحله‌ی ۱: چاپ، اتصال و برابری رشته، تبدیل عدد به رشته، خطا
    fn gen_old_runtime(&mut self) {
        let msg_oom = self.intern(&format!("{}\n", crate::i18n::tr("خطای زمان اجرا: حافظه‌ی heap تمام شد")));
        let l_oom = self.rt.oom;
        let lf = self.rt.fail;
        self.a.bind(l_oom);
        self.a.mov_rax_data(msg_oom);
        self.a.jmp(lf);

        // str_concat: rax = A، rcx = B  ->  rax = رشته‌ی تازه
        let l = self.rt.str_concat;
        self.a.bind(l);
        self.a.push(RAX);
        self.a.push(RCX);
        self.a.ld(RDI, RAX, 0);
        self.a.ld(RDX, RCX, 0);
        self.a.add(RDI, RDX);
        self.a.addi(RDI, 16);
        let al = self.rt.alloc;
        self.a.call(al);
        self.a.pop(R10); // B
        self.a.pop(RSI); // A
        self.a.ld(RCX, RSI, 0);
        self.a.ld(RDX, R10, 0);
        self.a.mov(R8, RCX);
        self.a.add(R8, RDX);
        self.a.st(RAX, 0, R8);
        self.a.ld(R8, RSI, 8);
        self.a.ld(R9, R10, 8);
        self.a.add(R8, R9);
        self.a.st(RAX, 8, R8);
        self.a.lea(RDI, RAX, 16);
        self.a.addi(RSI, 16);
        self.a.rep_movsb();
        self.a.lea(RSI, R10, 16);
        self.a.mov(RCX, RDX);
        self.a.rep_movsb();
        self.a.ret();

        // str_eq: rax = A، rcx = B  ->  rax = 0 یا 1
        let l = self.rt.str_eq;
        self.a.bind(l);
        let l_neq = self.a.new_label();
        self.a.raw(&[0x48, 0x8B, 0x10]); // mov rdx, [rax]
        self.a.raw(&[0x48, 0x3B, 0x11]); // cmp rdx, [rcx]
        self.a.jcc(JNE, l_neq);
        self.a.raw(&[0x48, 0x8D, 0x70, 0x10]); // lea rsi, [rax+16]
        self.a.raw(&[0x48, 0x8D, 0x79, 0x10]); // lea rdi, [rcx+16]
        self.a.raw(&[0x48, 0x89, 0xD1]); // mov rcx, rdx
        self.a.raw(&[0x31, 0xC0]); // xor eax, eax  (ZF=1 برای حالت طول صفر)
        self.a.raw(&[0xF3, 0xA6]); // repe cmpsb
        self.a.raw(&[0x0F, 0x94, 0xC0]); // sete al
        self.a.ret();
        self.a.bind(l_neq);
        self.a.raw(&[0x31, 0xC0]); // xor eax, eax
        self.a.ret();

        // bool_str: rax = 0/1  ->  رکورد "true" یا "false"
        let off_true = self.intern("true");
        let off_false = self.intern("false");
        let l = self.rt.bool_str;
        self.a.bind(l);
        let l_t = self.a.new_label();
        self.a.raw(&[0x48, 0x85, 0xC0]); // test rax, rax
        self.a.jcc(JNE, l_t);
        self.a.mov_rax_data(off_false);
        self.a.ret();
        self.a.bind(l_t);
        self.a.mov_rax_data(off_true);
        self.a.ret();

        // int_to_str: rax = عدد  ->  رکورد رشته (۴۸ بایت ثابت)
        let l = self.rt.int_to_str;
        self.a.bind(l);
        let l_pos = self.a.new_label();
        let l_loop = self.a.new_label();
        let l_nosign = self.a.new_label();
        self.a.raw(&[0x45, 0x31, 0xC9]); // xor r9d, r9d
        self.a.raw(&[0x48, 0x85, 0xC0]); // test rax, rax
        self.a.jcc(JNS, l_pos);
        self.a.raw(&[0x48, 0xF7, 0xD8]); // neg rax
        self.a.raw(&[0x41, 0xB9, 1, 0, 0, 0]); // mov r9d, 1
        self.a.bind(l_pos);
        self.a.raw(&[0x48, 0x83, 0xEC, 0x20]); // sub rsp, 32
        self.a.raw(&[0x4C, 0x8D, 0x44, 0x24, 0x20]); // lea r8, [rsp+32]
        self.a.raw(&[0x41, 0xBA, 10, 0, 0, 0]); // mov r10d, 10
        self.a.bind(l_loop);
        self.a.raw(&[0x31, 0xD2]); // xor edx, edx
        self.a.raw(&[0x49, 0xF7, 0xF2]); // div r10
        self.a.raw(&[0x80, 0xC2, 0x30]); // add dl, '0'
        self.a.raw(&[0x49, 0xFF, 0xC8]); // dec r8
        self.a.raw(&[0x41, 0x88, 0x10]); // mov [r8], dl
        self.a.raw(&[0x48, 0x85, 0xC0]); // test rax, rax
        self.a.jcc(JNE, l_loop);
        self.a.raw(&[0x4D, 0x85, 0xC9]); // test r9, r9
        self.a.jcc(JE, l_nosign);
        self.a.raw(&[0x49, 0xFF, 0xC8]); // dec r8
        self.a.raw(&[0x41, 0xC6, 0x00, 0x2D]); // mov byte [r8], '-'
        self.a.bind(l_nosign);
        self.a.raw(&[0x48, 0x8D, 0x54, 0x24, 0x20]); // lea rdx, [rsp+32]
        self.a.raw(&[0x4C, 0x29, 0xC2]); // sub rdx, r8   (طول)
        self.a.push(R8);
        self.a.push(RDX);
        self.a.movi(RDI, 48);
        let al = self.rt.alloc;
        self.a.call(al);
        self.a.pop(RDX);
        self.a.pop(R8);
        self.a.mov(R11, RAX);
        self.a.st(R11, 0, RDX);
        self.a.st(R11, 8, RDX);
        self.a.raw(&[0x49, 0x8D, 0x7B, 0x10]); // lea rdi, [r11+16]
        self.a.raw(&[0x4C, 0x89, 0xC6]); // mov rsi, r8
        self.a.raw(&[0x48, 0x89, 0xD1]); // mov rcx, rdx
        self.a.raw(&[0xF3, 0xA4]); // rep movsb
        self.a.raw(&[0x48, 0x83, 0xC4, 0x20]); // add rsp, 32
        self.a.raw(&[0x4C, 0x89, 0xD8]); // mov rax, r11
        self.a.ret();

        // print_str: rax = اشاره‌گر به رکورد رشته
        let l = self.rt.print_str;
        self.a.bind(l);
        self.a.raw(&[0x48, 0x8B, 0x10]); // mov rdx, [rax]
        self.a.raw(&[0x48, 0x8D, 0x70, 0x10]); // lea rsi, [rax+16]
        self.a.raw(&[0xB8, 1, 0, 0, 0]); // mov eax, 1
        self.a.raw(&[0xBF, 1, 0, 0, 0]); // mov edi, 1
        self.a.syscall();
        self.a.ret();

        // print_bool / print_int از طریق تبدیل به رشته
        let l = self.rt.print_bool;
        self.a.bind(l);
        let bs = self.rt.bool_str;
        self.a.call(bs);
        let ps = self.rt.print_str;
        self.a.jmp(ps);
        let l = self.rt.print_int;
        self.a.bind(l);
        let is = self.rt.int_to_str;
        self.a.call(is);
        self.a.jmp(ps);

        // newline و space
        for (l, ch) in [(self.rt.newline, 0x0Au8), (self.rt.space, 0x20u8)] {
            self.a.bind(l);
            self.a.raw(&[0x6A, ch]); // push ch
            self.a.raw(&[0x48, 0x89, 0xE6]); // mov rsi, rsp
            self.a.raw(&[0xBA, 1, 0, 0, 0]); // mov edx, 1
            self.a.raw(&[0xB8, 1, 0, 0, 0]); // mov eax, 1
            self.a.raw(&[0xBF, 1, 0, 0, 0]); // mov edi, 1
            self.a.syscall();
            self.a.raw(&[0x48, 0x83, 0xC4, 0x08]); // add rsp, 8
            self.a.ret();
        }

        // fail: rax = رکورد پیام؛ نوشتن در stderr و خروج با کد ۱
        self.a.bind(lf);
        self.a.raw(&[0x48, 0x8B, 0x10]); // mov rdx, [rax]
        self.a.raw(&[0x48, 0x8D, 0x70, 0x10]); // lea rsi, [rax+16]
        self.a.raw(&[0xB8, 1, 0, 0, 0]); // mov eax, 1
        self.a.raw(&[0xBF, 2, 0, 0, 0]); // mov edi, 2
        self.a.syscall();
        self.a.raw(&[0xBF, 1, 0, 0, 0]); // mov edi, 1
        self.a.raw(&[0xB8, 0x3C, 0, 0, 0]); // mov eax, 60
        self.a.syscall();
    }
}
