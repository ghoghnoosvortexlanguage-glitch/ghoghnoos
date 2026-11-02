// زبان ققنوس — مجوز ققنوس (LICENSE). backend بومی: کد ماشین x86-64 مستقیم از درخت نوع‌بررسی‌شده (D-057).
//
// مدل مقدار: هر مقدار ۸ بایت است. Int و Bool خام، Float بیت‌های f64، Str اشاره‌گر به [طول بایت][طول نویسه][بایت‌ها]
// (تغییرناپذیر). نوع‌های مرکب شیء heap با شمارنده‌ی ارجاع در خانه‌ی ۰ هستند و «کپی هنگام نوشتن» معنای مقداری
// مفسر را حفظ می‌کند:
//   شیء (struct، enum، Option، Result، تابع بی‌نام): [rc][mask][n][w0..wn-1]  (mask: کدام کلمه شیء است)
//   فهرست: [rc][flags][len][cap][buf]    Map: همان، با جفت‌های (کلید، مقدار) مرتب
// generic ها با تک‌ریخت‌سازی (monomorphization) کامپایل می‌شوند. بخش بزرگی از runtime به خود ققنوس نوشته شده
// (prelude.qq) و با همین backend کامپایل می‌شود.

use crate::asm::*;
use crate::ast::BinOp as B;
use crate::ast::*;
use crate::elf::{BASE, HEADERS};
use std::collections::{HashMap, HashSet};

mod gc;
mod moves;
mod rt;
mod tables;

pub const UNSUP: &str = "پشتیبانی‌نشده";
const PRELUDE: &str = include_str!("prelude.qq");
const COMPOSITE: &str = "struct، enum، match، فهرست و Map (فعلاً فقط در مفسر)";
const FNVAL: &str = "Option، Result، تابع بی‌نام و |> (فعلاً فقط در مفسر)";

type R<T> = Result<T, String>;

fn unsup<T>(what: &str) -> R<T> {
    Err(format!(
        "{}: {} هنوز در backend بومی پشتیبانی نمی‌شود (با دستور run اجرا کنید)",
        UNSUP, what
    ))
}

fn internal<T>(what: &str) -> R<T> {
    Err(format!("خطای داخلی کدساز: {}", what))
}

fn unknown() -> Type {
    Type::Param("?".into())
}

fn is_unknown(t: &Type) -> bool {
    matches!(t, Type::Param(n) if n == "?")
}

/// مقدارهایی که شیء heap با شمارنده‌ی ارجاع هستند
fn is_obj(t: &Type) -> bool {
    matches!(
        t,
        Type::Array(_) | Type::Map(..) | Type::Named(_) | Type::App(..) | Type::Option(_) | Type::Result(..) | Type::Func(..)
    )
}

/// بخش‌های نامعلوم a را از b پر می‌کند
fn merge(a: &Type, b: &Type) -> Type {
    if is_unknown(a) {
        return b.clone();
    }
    match (a, b) {
        (Type::Array(x), Type::Array(y)) => Type::Array(Box::new(merge(x, y))),
        (Type::Map(k, v), Type::Map(k2, v2)) => Type::Map(Box::new(merge(k, k2)), Box::new(merge(v, v2))),
        (Type::Option(x), Type::Option(y)) => Type::Option(Box::new(merge(x, y))),
        (Type::Result(x, e), Type::Result(y, f)) => Type::Result(Box::new(merge(x, y)), Box::new(merge(e, f))),
        (Type::Func(p, r), Type::Func(q, s)) if p.len() == q.len() => {
            Type::Func(p.iter().zip(q).map(|(x, y)| merge(x, y)).collect(), Box::new(merge(r, s)))
        }
        (Type::App(n, xs), Type::App(m, ys)) if n == m && xs.len() == ys.len() => {
            Type::App(n.clone(), xs.iter().zip(ys).map(|(x, y)| merge(x, y)).collect())
        }
        _ => a.clone(),
    }
}

fn apply(t: &Type, s: &HashMap<String, Type>) -> Type {
    match t {
        Type::Param(n) => s.get(n).cloned().unwrap_or_else(|| t.clone()),
        Type::Named(n) => s.get(n).cloned().unwrap_or_else(|| t.clone()),
        Type::Array(x) => Type::Array(Box::new(apply(x, s))),
        Type::Map(k, v) => Type::Map(Box::new(apply(k, s)), Box::new(apply(v, s))),
        Type::Option(x) => Type::Option(Box::new(apply(x, s))),
        Type::Result(x, e) => Type::Result(Box::new(apply(x, s)), Box::new(apply(e, s))),
        Type::Func(p, r) => Type::Func(p.iter().map(|x| apply(x, s)).collect(), Box::new(apply(r, s))),
        Type::App(n, xs) => Type::App(n.clone(), xs.iter().map(|x| apply(x, s)).collect()),
        _ => t.clone(),
    }
}

/// پارامترهای نوعی که هنوز حل نشده‌اند «نامعلوم» می‌شوند
fn erase(t: &Type, tparams: &[String]) -> Type {
    match t {
        Type::Param(n) | Type::Named(n) if tparams.contains(n) => unknown(),
        Type::Array(x) => Type::Array(Box::new(erase(x, tparams))),
        Type::Map(k, v) => Type::Map(Box::new(erase(k, tparams)), Box::new(erase(v, tparams))),
        Type::Option(x) => Type::Option(Box::new(erase(x, tparams))),
        Type::Result(x, e) => Type::Result(Box::new(erase(x, tparams)), Box::new(erase(e, tparams))),
        Type::Func(p, r) => Type::Func(p.iter().map(|x| erase(x, tparams)).collect(), Box::new(erase(r, tparams))),
        Type::App(n, xs) => Type::App(n.clone(), xs.iter().map(|x| erase(x, tparams)).collect()),
        _ => t.clone(),
    }
}

fn unify(p: &Type, a: &Type, tparams: &[String], s: &mut HashMap<String, Type>) {
    if is_unknown(a) {
        return;
    }
    match (p, a) {
        (Type::Param(n), _) | (Type::Named(n), _) if tparams.contains(n) => {
            let cur = s.get(n).cloned().unwrap_or_else(unknown);
            s.insert(n.clone(), merge(&cur, a));
        }
        (Type::Array(x), Type::Array(y)) | (Type::Option(x), Type::Option(y)) => unify(x, y, tparams, s),
        (Type::Map(k, v), Type::Map(k2, v2)) | (Type::Result(k, v), Type::Result(k2, v2)) => {
            unify(k, k2, tparams, s);
            unify(v, v2, tparams, s);
        }
        (Type::Func(ps, r), Type::Func(qs, r2)) => {
            for (x, y) in ps.iter().zip(qs) {
                unify(x, y, tparams, s);
            }
            unify(r, r2, tparams, s);
        }
        (Type::App(_, xs), Type::App(_, ys)) => {
            for (x, y) in xs.iter().zip(ys) {
                unify(x, y, tparams, s);
            }
        }
        _ => {}
    }
}

#[derive(Clone)]
struct Inst {
    label: usize,
    params: Vec<Type>,
    ret: Type,
}

struct Frame {
    scopes: Vec<HashMap<String, (i32, Type)>>,
    /// خانه‌هایی که یک ارجاع شمرده‌شده دارند و هنگام خروج از تابع رها می‌شوند (D-062)
    owned: Vec<(i32, Type)>,
    /// جای عدد خانه‌ها در دستور صفر کردن قاب
    zero_pos: usize,
    nslots: i32,
    loops: Vec<(usize, usize)>,
    epilogue: usize,
    ret: Type,
}

impl Frame {
    fn new() -> Self {
        Frame { scopes: vec![HashMap::new()], owned: Vec::new(), zero_pos: 0, nslots: 0, loops: Vec::new(), epilogue: 0, ret: Type::Unit }
    }
}

/// برچسب روال‌های زمان اجرا (کد ماشین دست‌نویس در rt.rs)
#[derive(Default)]
struct Rt {
    print_int: usize,
    print_str: usize,
    print_bool: usize,
    newline: usize,
    space: usize,
    fail: usize,
    oom: usize,
    str_concat: usize,
    str_eq: usize,
    str_cmp: usize,
    int_to_str: usize,
    bool_str: usize,
    alloc: usize,
    obj_new: usize,
    obj_copy: usize,
    seq_new: usize,
    seq_copy: usize,
    seq_reserve: usize,
    seq_insert: usize,
    seq_remove: usize,
    map_find: usize,
    map_slot: usize,
    map_flush: usize,
    map_flush_any: usize,
    drop: usize,
    drop_vals: usize,
    sb_new: usize,
    sb_add: usize,
    sb_byte: usize,
    str_from: usize,
    write_err: usize,
    exit: usize,
}

struct Gen {
    a: Asm,
    /// خواندن‌هایی از متغیر که مالکیت را منتقل می‌کنند (moves.rs)
    moves: HashSet<usize>,
    /// نشانی کپی‌های موقت عبارت که نشان انتقال گرفته‌اند (با رها شدن کپی پاک می‌شوند)
    clone_marks: Vec<usize>,
    data: Vec<u8>,
    strs: HashMap<String, usize>,
    structs: HashMap<String, StructDef>,
    enums: HashMap<String, EnumDef>,
    funcs: HashMap<String, Func>,
    prelude: HashSet<String>,
    insts: HashMap<String, Inst>,
    pending: Vec<(String, HashMap<String, Type>, String)>,
    globals: HashMap<String, (usize, Type)>,
    f: Frame,
    subst: HashMap<String, Type>,
    adapters: HashMap<String, usize>,
    err_stubs: Vec<(usize, usize)>,
    err_labels: HashMap<(usize, String), usize>,
    sites: HashMap<usize, usize>,
    tables: HashMap<String, (usize, usize)>,
    line: usize,
    main_path: String,
    argv_slot: usize,
    data_end_patch: usize,
    rt: Rt,
}

fn cc_for(op: BinOp) -> u8 {
    match op {
        B::Eq => SETE,
        B::Ne => SETNE,
        B::Lt => SETL,
        B::Le => SETLE,
        B::Gt => SETG,
        _ => SETGE,
    }
}

fn parse_prelude() -> R<Program> {
    let toks = crate::lexer::lex(PRELUDE).map_err(|e| format!("prelude: {}", e))?;
    let mut p = crate::parser::Parser::new(toks);
    p.parse_program().map_err(|e| format!("prelude: {}", e))
}

/// `main_path`: مسیر کامل منبع برنامه؛ arg(0) در کد بومی همین است (مثل مفسر و بسته‌ی خودبسنده)
pub fn generate(p: &Program, main_path: &str) -> R<(Vec<u8>, Vec<u8>)> {
    let pre = parse_prelude()?;
    let mut g = Gen {
        a: Asm::new(),
        data: Vec::new(),
        strs: HashMap::new(),
        structs: HashMap::new(),
        enums: HashMap::new(),
        funcs: HashMap::new(),
        prelude: HashSet::new(),
        insts: HashMap::new(),
        pending: Vec::new(),
        globals: HashMap::new(),
        f: Frame::new(),
        subst: HashMap::new(),
        adapters: HashMap::new(),
        moves: HashSet::new(),
        clone_marks: Vec::new(),
        err_stubs: Vec::new(),
        err_labels: HashMap::new(),
        sites: HashMap::new(),
        tables: HashMap::new(),
        line: 0,
        main_path: main_path.to_string(),
        argv_slot: 0,
        data_end_patch: 0,
        rt: Rt::default(),
    };
    g.rt_labels();
    let pre_globals = pre.globals.clone();
    // نام تکراری در prelude بی‌صدا جای تعریف قبلی را می‌گرفت؛ جلویش گرفته می‌شود
    let mut seen = HashSet::new();
    for f in &pre.funcs {
        if !seen.insert(f.name.clone()) {
            return Err(format!("prelude: {}", crate::i18n::tr(&format!("تابع «{}» دوباره تعریف شده است", f.name))));
        }
    }
    for f in pre.funcs {
        g.prelude.insert(f.name.clone());
        g.funcs.insert(f.name.clone(), f);
    }
    for s in pre.structs.iter().chain(&p.structs) {
        g.structs.insert(s.name.clone(), s.clone());
    }
    for e in &p.enums {
        g.enums.insert(e.name.clone(), e.clone());
    }
    for f in &p.funcs {
        g.prelude.remove(&f.name);
        g.funcs.insert(f.name.clone(), f.clone());
    }

    // نقطه‌ی شروع: [rsp] = argc، [rsp+8..] = argv
    g.argv_slot = g.data.len();
    g.data.extend_from_slice(&[0; 8]);
    g.a.mov(RBX, RSP);
    g.a.mov_data(RCX, g.argv_slot);
    g.a.st(RCX, 0, RSP);
    g.gen_heap_init();
    g.a.mov_rbp_rsp();
    let pos = g.a.sub_rsp_imm32(0);
    g.zero_frame();
    for gl in pre_globals.iter().chain(&p.globals) {
        g.line = gl.line;
        // جای سراسری‌ها هم‌تراز ۸ تا جمع‌آوری زباله آن‌ها را ببیند
        while g.data.len() % 8 != 0 {
            g.data.push(0);
        }
        let off = g.data.len();
        g.data.extend_from_slice(&[0; 8]);
        let want = gl.ty.as_ref().map(|t| g.res(t));
        let t = g.value(&gl.value, want.as_ref())?;
        let t = match want {
            Some(w) => merge(&w, &t),
            None => t,
        };
        g.a.mov_data(RCX, off);
        g.a.st(RCX, 0, RAX);
        g.globals.insert(gl.name.clone(), (off, t));
    }
    g.moves = moves::of_body(&[], &p.main);
    g.gen_stmts(&p.main)?;
    g.patch_frame(pos);
    g.a.xor(RDI, RDI);
    let ex = g.rt.exit;
    g.a.jmp(ex);

    while let Some((name, subst, key)) = g.pending.pop() {
        g.compile_inst(&name, subst, &key)?;
    }
    g.gen_runtime();
    g.finish()
}

impl Gen {
    fn finish(mut self) -> R<(Vec<u8>, Vec<u8>)> {
        let stubs = std::mem::take(&mut self.err_stubs);
        for (l, msg) in stubs {
            self.a.bind(l);
            self.a.mov_data(RAX, msg);
            let f = self.rt.fail;
            self.a.jmp(f);
        }
        // کد و داده هم‌تراز ۸ (پیمایش ریشه‌های بخش داده کلمه‌به‌کلمه است)
        while self.a.code.len() % 8 != 0 {
            self.a.raw(&[0x90]);
        }
        while self.data.len() % 8 != 0 {
            self.data.push(0);
        }
        let dl = self.data.len() as u64;
        let p = self.data_end_patch;
        self.a.code[p..p + 8].copy_from_slice(&dl.to_le_bytes());
        self.a.finish()?;
        let code_len = self.a.code.len();
        let fixups = self.a.data_fixups.clone();
        for (pos, off) in fixups {
            let addr = BASE + HEADERS as u64 + code_len as u64 + off as u64;
            self.a.code[pos..pos + 8].copy_from_slice(&addr.to_le_bytes());
        }
        Ok((self.a.code, self.data))
    }

    /// رشته در بخش داده: [طول بایت: 8][طول نویسه: 8][بایت‌ها]
    fn intern(&mut self, s: &str) -> usize {
        if let Some(&off) = self.strs.get(s) {
            return off;
        }
        let off = self.data.len();
        self.data.extend_from_slice(&(s.len() as u64).to_le_bytes());
        self.data.extend_from_slice(&(s.chars().count() as u64).to_le_bytes());
        self.data.extend_from_slice(s.as_bytes());
        self.strs.insert(s.to_string(), off);
        off
    }

    /// متن کامل خطای زمان اجرا برای خط فعلی (ترجمه‌شده در زمان ساخت)
    fn rt_message(&self, line: usize, msg: &str) -> String {
        let full = crate::fix_lines(&format!("خطای زمان اجرا [خط {}]: {}", line, msg));
        crate::i18n::tr(&full)
    }

    /// برچسبی که پیام خطای ثابت را چاپ می‌کند و با کد ۱ خارج می‌شود
    fn err_label(&mut self, msg: &str) -> usize {
        let key = (self.line, msg.to_string());
        if let Some(&l) = self.err_labels.get(&key) {
            return l;
        }
        let text = format!("{}\n", self.rt_message(self.line, msg));
        let off = self.intern(&text);
        let l = self.a.new_label();
        self.err_stubs.push((l, off));
        self.err_labels.insert(key, l);
        l
    }

    /// پیشوند خطای زمان اجرای این خط با جای پیام (\u{2}) برای توابع prelude
    fn site(&mut self) -> usize {
        if let Some(&o) = self.sites.get(&self.line) {
            return o;
        }
        let text = self.rt_message(self.line, "\u{2}");
        let o = self.intern(&text);
        self.sites.insert(self.line, o);
        o
    }

    fn alloc_slot(&mut self) -> i32 {
        self.f.nslots += 1;
        -8 * self.f.nslots
    }

    fn lookup(&self, name: &str) -> Option<(i32, Type)> {
        self.f.scopes.iter().rev().find_map(|s| s.get(name).cloned())
    }

    fn declare(&mut self, name: &str, off: i32, t: Type) {
        self.f.scopes.last_mut().unwrap().insert(name.to_string(), (off, t));
    }

    fn res(&self, t: &Type) -> Type {
        apply(t, &self.subst)
    }

    fn is_local_or_global(&self, n: &str) -> bool {
        self.lookup(n).is_some() || self.globals.contains_key(n)
    }

    // ---------------- اطلاعات نوع‌ها ----------------

    /// فیلدهای struct (با جایگزینی پارامترهای نوع)
    fn struct_fields(&self, t: &Type) -> Option<(String, Vec<(String, Type)>)> {
        let (name, args) = match t {
            Type::Named(n) => (n.clone(), vec![]),
            Type::App(n, a) => (n.clone(), a.clone()),
            _ => return None,
        };
        let d = self.structs.get(&name)?;
        let s: HashMap<String, Type> = d.type_params.iter().cloned().zip(args.iter().cloned()).collect();
        Some((name, d.fields.iter().map(|(n, ft)| (n.clone(), apply(ft, &s))).collect()))
    }

    /// حالت‌های enum، Option و Result: (نام حالت، فیلدها)؛ شماره‌ی حالت = برچسب
    fn variants(&self, t: &Type) -> Option<Vec<(String, Vec<(String, Type)>)>> {
        match t {
            Type::Option(x) => Some(vec![("None".into(), vec![]), ("Some".into(), vec![("value".into(), (**x).clone())])]),
            Type::Result(x, e) => Some(vec![
                ("Ok".into(), vec![("value".into(), (**x).clone())]),
                ("Err".into(), vec![("error".into(), (**e).clone())]),
            ]),
            Type::Named(n) => self.enums.get(n).map(|d| d.variants.clone()),
            _ => None,
        }
    }

    fn mask_of(types: &[Type], first: usize) -> i64 {
        let mut m = 0i64;
        for (i, t) in types.iter().enumerate() {
            if is_obj(t) && i + first < 63 {
                m |= 1 << (i + first);
            }
        }
        m
    }

    /// نوع ایستای عبارت‌های مکان‌دار بدون تولید کد
    fn peek_type(&self, e: &Expr) -> Option<Type> {
        match e {
            Expr::Var(n, _) => self.lookup(n).map(|x| x.1).or_else(|| self.globals.get(n).map(|x| x.1.clone())),
            Expr::Field(b, f, _) => {
                let bt = self.peek_type(b)?;
                let (_, fs) = self.struct_fields(&bt)?;
                fs.into_iter().find(|(n, _)| n == f).map(|x| x.1)
            }
            Expr::Index(b, _, _) => match self.peek_type(b)? {
                Type::Array(t) => Some(*t),
                Type::Map(_, v) => Some(*v),
                _ => None,
            },
            _ => None,
        }
    }

    fn is_place(e: &Expr) -> bool {
        match e {
            Expr::Var(..) => true,
            Expr::Field(b, _, _) | Expr::Index(b, _, _) => Self::is_place(b),
            _ => false,
        }
    }

    // ---------------- تابع‌ها ----------------

    fn instance(&mut self, name: &str, subst: &HashMap<String, Type>) -> R<Inst> {
        let f = match self.funcs.get(name) {
            Some(f) => f.clone(),
            None => return internal("تابع پیدا نشد"),
        };
        let tps: Vec<String> = f.type_params.iter().map(|x| x.0.clone()).collect();
        let s: HashMap<String, Type> = subst.iter().filter(|(k, _)| tps.contains(k)).map(|(k, v)| (k.clone(), v.clone())).collect();
        let params: Vec<Type> = f.params.iter().map(|p| erase(&apply(&p.ty, &s), &tps)).collect();
        let ret = erase(&apply(&f.ret, &s), &tps);
        let key = if tps.is_empty() {
            name.to_string()
        } else {
            let args: Vec<String> = tps.iter().map(|t| s.get(t).map(|x| x.name()).unwrap_or("?".into())).collect();
            format!("{}[{}]", name, args.join(", "))
        };
        if let Some(i) = self.insts.get(&key) {
            return Ok(i.clone());
        }
        let label = self.a.new_label();
        let inst = Inst { label, params, ret };
        self.insts.insert(key.clone(), inst.clone());
        self.pending.push((name.to_string(), s, key));
        Ok(inst)
    }

    fn compile_inst(&mut self, name: &str, subst: HashMap<String, Type>, key: &str) -> R<()> {
        let f = self.funcs[name].clone();
        let inst = self.insts[key].clone();
        let old_subst = std::mem::replace(&mut self.subst, subst);
        let old = std::mem::replace(&mut self.f, Frame::new());
        self.a.bind(inst.label);
        self.a.push_rbp();
        self.a.mov_rbp_rsp();
        let pos = self.a.sub_rsp_imm32(0);
        self.zero_frame();
        let n = f.params.len();
        let mut pslots = Vec::new();
        for (i, (q, t)) in f.params.iter().zip(&inst.params).enumerate() {
            let off = 16 + 8 * ((n - 1 - i) as i32);
            self.declare(&q.name, off, t.clone());
            pslots.push((off, t.clone()));
        }
        self.f.ret = inst.ret.clone();
        self.f.epilogue = self.a.new_label();
        self.line = f.line;
        let pnames: Vec<String> = f.params.iter().map(|q| q.name.clone()).collect();
        let outer_moves = std::mem::replace(&mut self.moves, moves::of_body(&pnames, &f.body));
        let r = self.gen_stmts(&f.body);
        self.moves = outer_moves;
        let ep = self.f.epilogue;
        self.a.bind(ep);
        self.drop_frame(&pslots);
        self.a.mov_rsp_rbp();
        self.a.pop_rbp();
        self.a.ret();
        self.patch_frame(pos);
        self.f = old;
        self.subst = old_subst;
        r
    }

    /// فراخوانی تابع ققنوس (کاربر یا prelude). `pre`: نوع آرگومان‌هایی که از قبل push شده‌اند
    fn call_fn(&mut self, name: &str, pre: &[Type], args: &[Expr], want: Option<&Type>) -> R<Type> {
        let f = self.funcs[name].clone();
        let tps: Vec<String> = f.type_params.iter().map(|x| x.0.clone()).collect();
        let mut s: HashMap<String, Type> = HashMap::new();
        for (p, t) in f.params.iter().zip(pre) {
            unify(&p.ty, t, &tps, &mut s);
        }
        let with_site = self.prelude.contains(name)
            && f.params.last().map(|p| p.name == "site").unwrap_or(false)
            && pre.len() + args.len() + 1 == f.params.len();
        if pre.len() + args.len() + with_site as usize != f.params.len() {
            return internal("نوع‌های ناسازگار (خطای داخلی)");
        }
        if let Some(w) = want {
            unify(&f.ret, w, &tps, &mut s);
        }
        for (j, a) in args.iter().enumerate() {
            let pt = erase(&apply(&f.params[pre.len() + j].ty, &s), &tps);
            let t = self.value(a, Some(&pt))?;
            self.a.push_rax();
            unify(&f.params[pre.len() + j].ty, &t, &tps, &mut s);
        }
        if with_site {
            let o = self.site();
            self.a.mov_data(RAX, o);
            self.a.push_rax();
        }
        let inst = self.instance(name, &s)?;
        let counted = !self.prelude.contains(name);
        self.enter(counted);
        self.a.call(inst.label);
        self.leave(counted);
        if !f.params.is_empty() {
            self.a.add_rsp_imm32(8 * f.params.len() as u32);
        }
        Ok(inst.ret)
    }

    /// فراخوانی تابع prelude با مقدارهایی که از قبل push شده‌اند
    fn call_pushed(&mut self, name: &str, types: &[Type]) -> R<Type> {
        self.call_fn(name, types, &[], None)
    }

    /// rax را آرگومان یگانه‌ی تابع prelude می‌کند
    fn call_rax(&mut self, name: &str, t: &Type) -> R<Type> {
        self.a.push_rax();
        self.call_pushed(name, std::slice::from_ref(t))
    }

    // ---------------- دستورها ----------------

    fn gen_stmts(&mut self, stmts: &[Stmt]) -> R<()> {
        for s in stmts {
            self.gen_stmt(s)?;
        }
        Ok(())
    }

    fn gen_block(&mut self, stmts: &[Stmt]) -> R<()> {
        self.f.scopes.push(HashMap::new());
        let r = self.gen_stmts(stmts);
        self.f.scopes.pop();
        r
    }

    fn set_line(&mut self, l: usize) {
        if l > 0 {
            self.line = l;
        }
    }

    fn gen_stmt(&mut self, s: &Stmt) -> R<()> {
        match s {
            Stmt::Let { name, ty, value, line, .. } => {
                self.set_line(*line);
                let want = ty.as_ref().map(|t| self.res(t));
                let t = self.value(value, want.as_ref())?;
                let t = match want {
                    Some(w) => merge(&w, &t),
                    None => t,
                };
                let off = self.alloc_slot();
                // در حلقه همین خانه دوباره پر می‌شود: مقدار دور قبل رها می‌شود
                self.drop_slot_keep(off, &t);
                self.a.store_rbp_rax(off);
                self.own(off, &t);
                self.declare(name, off, t);
                Ok(())
            }
            Stmt::Assign { name, value, line } => {
                self.set_line(*line);
                if let Some((off, vt)) = self.lookup(name) {
                    let t = self.value(value, Some(&vt))?;
                    let m0 = merge(&vt, &t);
                    self.drop_slot_keep(off, &m0);
                    self.a.store_rbp_rax(off);
                    self.own(off, &m0);
                    if vt != t {
                        let m = merge(&vt, &t);
                        for sc in self.f.scopes.iter_mut().rev() {
                            if let Some(x) = sc.get_mut(name) {
                                x.1 = m;
                                break;
                            }
                        }
                    }
                    return Ok(());
                }
                if let Some((off, vt)) = self.globals.get(name).cloned() {
                    self.value(value, Some(&vt))?;
                    if is_obj(&vt) {
                        self.a.push_rax();
                        self.a.mov_data(RCX, off);
                        self.a.ld(RDI, RCX, 0);
                        self.call_drop();
                        self.a.pop_rax();
                    }
                    self.a.mov_data(RCX, off);
                    self.a.st(RCX, 0, RAX);
                    return Ok(());
                }
                internal("متغیر پیدا نشد")
            }
            Stmt::AssignPath { target, value, line } => {
                self.set_line(*line);
                let tt = self.peek_type(target);
                self.value(value, tt.as_ref())?;
                self.a.push_rax();
                let et = self.place(target, true)?;
                // مقدار قبلی آن خانه رها می‌شود
                if is_obj(&et) {
                    self.a.push_rax();
                    self.a.ld(RDI, RAX, 0);
                    self.call_drop();
                    self.a.pop_rax();
                }
                self.a.pop(RCX);
                self.a.st(RAX, 0, RCX);
                Ok(())
            }
            Stmt::Expr(e, line) => {
                self.set_line(*line);
                let t = self.expr(e, None)?;
                self.drop_rax(&t);
                Ok(())
            }
            Stmt::If { branches, else_body, line } => {
                self.set_line(*line);
                let end = self.a.new_label();
                for (c, b) in branches {
                    self.expr(c, Some(&Type::Bool))?;
                    self.a.test_rax_rax();
                    let next = self.a.new_label();
                    self.a.jcc(JE, next);
                    self.gen_block(b)?;
                    self.a.jmp(end);
                    self.a.bind(next);
                }
                if let Some(b) = else_body {
                    self.gen_block(b)?;
                }
                self.a.bind(end);
                Ok(())
            }
            Stmt::While { cond, body, line } => {
                self.set_line(*line);
                let top = self.a.new_label();
                let end = self.a.new_label();
                self.a.bind(top);
                self.expr(cond, Some(&Type::Bool))?;
                self.a.test_rax_rax();
                self.a.jcc(JE, end);
                self.f.loops.push((top, end));
                let r = self.gen_block(body);
                self.f.loops.pop();
                r?;
                self.a.jmp(top);
                self.a.bind(end);
                Ok(())
            }
            Stmt::For { var, start, end, body, line } => {
                self.set_line(*line);
                self.expr(start, Some(&Type::Int))?;
                let var_off = self.alloc_slot();
                self.a.store_rbp_rax(var_off);
                self.expr(end, Some(&Type::Int))?;
                let end_off = self.alloc_slot();
                self.a.store_rbp_rax(end_off);
                let top = self.a.new_label();
                let cont = self.a.new_label();
                let done = self.a.new_label();
                self.a.bind(top);
                self.a.load_rax_rbp(var_off);
                self.a.load_rcx_rbp(end_off);
                self.a.cmp_rax_rcx();
                self.a.jcc(JGE, done);
                let mut m = HashMap::new();
                m.insert(var.clone(), (var_off, Type::Int));
                self.f.scopes.push(m);
                self.f.loops.push((cont, done));
                let r = self.gen_block(body);
                self.f.loops.pop();
                self.f.scopes.pop();
                r?;
                self.a.bind(cont);
                self.a.load_rax_rbp(var_off);
                self.a.add_rax_1();
                self.a.store_rbp_rax(var_off);
                self.a.jmp(top);
                self.a.bind(done);
                Ok(())
            }
            Stmt::ForEach { var, iter, body, line } => {
                self.set_line(*line);
                let it = self.value(iter, None)?;
                let et = match &it {
                    Type::Array(t) => (**t).clone(),
                    Type::Map(k, _) => {
                        let k = (**k).clone();
                        self.call_rax("__map_keys", &it)?;
                        k
                    }
                    Type::Str => {
                        self.call_rax("__str_chars", &Type::Str)?;
                        Type::Str
                    }
                    _ => return internal("نوع‌های ناسازگار (خطای داخلی)"),
                };
                let arr = self.alloc_slot();
                let arr_t = Type::Array(Box::new(et.clone()));
                self.drop_slot_keep(arr, &arr_t);
                self.a.store_rbp_rax(arr);
                self.own(arr, &arr_t);
                let idx = self.alloc_slot();
                self.a.xor_eax_eax();
                self.a.store_rbp_rax(idx);
                let var_off = self.alloc_slot();
                let top = self.a.new_label();
                let cont = self.a.new_label();
                let done = self.a.new_label();
                self.a.bind(top);
                self.a.load_rax_rbp(idx);
                self.a.load_rcx_rbp(arr);
                self.a.ld(RDX, RCX, 16);
                self.a.cmp(RAX, RDX);
                self.a.jcc(JGE, done);
                self.a.ld(RDX, RCX, 32);
                self.a.ldx(RAX, RDX, RAX, 0);
                self.bump(&et);
                self.drop_slot_keep(var_off, &et);
                self.a.store_rbp_rax(var_off);
                self.own(var_off, &et);
                let mut m = HashMap::new();
                m.insert(var.clone(), (var_off, et));
                self.f.scopes.push(m);
                self.f.loops.push((cont, done));
                let r = self.gen_block(body);
                self.f.loops.pop();
                self.f.scopes.pop();
                r?;
                self.a.bind(cont);
                self.a.load_rax_rbp(idx);
                self.a.add_rax_1();
                self.a.store_rbp_rax(idx);
                self.a.jmp(top);
                self.a.bind(done);
                // پایان حلقه: فهرست پیمایش رها می‌شود
                if is_obj(&arr_t) {
                    self.a.ld(RDI, RBP, arr);
                    self.call_drop();
                    self.a.xor(RAX, RAX);
                    self.a.store_rbp_rax(arr);
                }
                Ok(())
            }
            Stmt::Match { subject, arms, line } => {
                self.set_line(*line);
                let st = self.expr(subject, None)?;
                let slot = self.alloc_slot();
                self.drop_slot_keep(slot, &st);
                self.a.store_rbp_rax(slot);
                self.own(slot, &st);
                let end = self.a.new_label();
                for arm in arms {
                    self.set_line(arm.line);
                    let next = self.a.new_label();
                    let mut scope = HashMap::new();
                    match &arm.pat {
                        Pattern::Wild => {}
                        Pattern::Int(v) => {
                            self.a.load_rax_rbp(slot);
                            self.a.movi(RCX, *v);
                            self.a.cmp(RAX, RCX);
                            self.a.jcc(JNE, next);
                        }
                        Pattern::Bool(b) => {
                            self.a.load_rax_rbp(slot);
                            self.a.movi(RCX, *b as i64);
                            self.a.cmp(RAX, RCX);
                            self.a.jcc(JNE, next);
                        }
                        Pattern::Str(lit) => {
                            let o = self.intern(lit);
                            self.a.load_rax_rbp(slot);
                            self.a.mov_data(RCX, o);
                            let l = self.rt.str_eq;
                            self.a.call(l);
                            self.a.test_rax_rax();
                            self.a.jcc(JE, next);
                        }
                        Pattern::Variant(name, binds) => {
                            let vs = match self.variants(&st) {
                                Some(v) => v,
                                None => return internal("نوع‌های ناسازگار (خطای داخلی)"),
                            };
                            let tag = match vs.iter().position(|v| &v.0 == name) {
                                Some(t) => t,
                                None => return internal("نوع‌های ناسازگار (خطای داخلی)"),
                            };
                            self.a.load_rax_rbp(slot);
                            self.a.ld(RCX, RAX, 24);
                            self.a.cmpi(RCX, tag as i32);
                            self.a.jcc(JNE, next);
                            for (j, b) in binds.iter().enumerate() {
                                let ft = vs[tag].1.get(j).map(|x| x.1.clone()).unwrap_or(Type::Unit);
                                self.a.load_rax_rbp(slot);
                                self.a.ld(RAX, RAX, 32 + 8 * j as i32);
                                self.bump(&ft);
                                let off = self.alloc_slot();
                                self.drop_slot_keep(off, &ft);
                                self.a.store_rbp_rax(off);
                                self.own(off, &ft);
                                scope.insert(b.clone(), (off, ft));
                            }
                        }
                    }
                    self.f.scopes.push(scope);
                    let r = self.gen_block(&arm.body);
                    self.f.scopes.pop();
                    r?;
                    self.a.jmp(end);
                    self.a.bind(next);
                }
                self.a.bind(end);
                if is_obj(&st) {
                    self.a.ld(RDI, RBP, slot);
                    self.call_drop();
                    self.a.xor(RAX, RAX);
                    self.a.store_rbp_rax(slot);
                }
                Ok(())
            }
            Stmt::Return(e, line) => {
                self.set_line(*line);
                if let Some(x) = e {
                    let rt = self.f.ret.clone();
                    self.value(x, Some(&rt))?;
                }
                let ep = self.f.epilogue;
                self.a.jmp(ep);
                Ok(())
            }
            Stmt::Break(_) => match self.f.loops.last() {
                Some(&(_, brk)) => {
                    self.a.jmp(brk);
                    Ok(())
                }
                None => internal("break خارج از حلقه"),
            },
            Stmt::Continue(_) => match self.f.loops.last() {
                Some(&(cont, _)) => {
                    self.a.jmp(cont);
                    Ok(())
                }
                None => internal("continue خارج از حلقه"),
            },
        }
    }

    /// پیش از فراخوانی: عمق تابع‌های کاربر و بستارها مثل مفسر (حداکثر ۲۰٬۰۰۰) و مرز پشته؛ خطا با خط فراخوانی
    fn enter(&mut self, counted: bool) {
        let l = self.err_label("عمق بازگشت بیش از حد مجاز است (سرریز پشته)");
        if counted {
            self.a.ld(RCX, R15, gc::M_DEPTH);
            self.a.ld(RDX, R15, gc::M_DEPTH_MAX);
            self.a.cmp(RCX, RDX);
            self.a.jcc(JAE, l);
            self.a.addi(RCX, 1);
            self.a.st(R15, gc::M_DEPTH, RCX);
        }
        self.a.ld(RCX, R15, gc::M_STACK_LIMIT);
        self.a.cmp(RSP, RCX);
        self.a.jcc(JB, l);
    }

    fn leave(&mut self, counted: bool) {
        if counted {
            self.a.ld(RCX, R15, gc::M_DEPTH);
            self.a.subi(RCX, 1);
            self.a.st(R15, gc::M_DEPTH, RCX);
        }
    }

    // ---------------- مقدار و شمارش ارجاع ----------------

    /// قاب تازه را صفر می‌کند (تا رها کردن خانه‌های هنوز مقدارنگرفته بی‌اثر باشد)؛ تعداد بعداً پر می‌شود
    fn zero_frame(&mut self) {
        self.a.mov(RDI, RSP);
        self.a.raw(&[0xB9]); // mov ecx, imm32
        self.f.zero_pos = self.a.code.len();
        self.a.raw(&[0; 4]);
        self.a.xor_eax_eax();
        self.a.raw(&[0xF3, 0x48, 0xAB]); // rep stosq
    }

    fn patch_frame(&mut self, pos: usize) {
        self.a.patch_u32(pos, (self.f.nslots * 8) as u32);
        let z = self.f.zero_pos;
        self.a.patch_u32(z, self.f.nslots as u32);
    }

    /// خانه‌ی rbp+off یک ارجاع شمرده‌شده نگه می‌دارد
    fn own(&mut self, off: i32, t: &Type) {
        if is_obj(t) && !self.f.owned.iter().any(|x| x.0 == off) {
            self.f.owned.push((off, t.clone()));
        }
    }

    /// rdi = شیء: یک ارجاع کم
    fn call_drop(&mut self) {
        let l = self.rt.drop;
        self.a.call(l);
    }

    /// مقدار قبلی خانه‌ی rbp+off را رها می‌کند (rax حفظ می‌شود)
    fn drop_slot_keep(&mut self, off: i32, t: &Type) {
        if !is_obj(t) {
            return;
        }
        self.a.push_rax();
        self.a.ld(RDI, RBP, off);
        self.call_drop();
        self.a.pop_rax();
    }

    /// rax = نتیجه (نگه داشته می‌شود)، [rsp] = ارجاعی که باید رها شود و از پشته برداشته شود
    fn drop_under(&mut self, t: &Type) {
        if is_obj(t) {
            self.a.push_rax();
            self.a.ld(RDI, RSP, 8);
            self.call_drop();
            self.a.pop_rax();
        }
        self.a.add_rsp_imm32(8);
    }

    /// rax = شیء موقتی که دیگر لازم نیست
    fn drop_rax(&mut self, t: &Type) {
        if is_obj(t) {
            self.a.mov(RDI, RAX);
            self.call_drop();
        }
    }

    /// پایان تابع: rax (مقدار برگشتی) حفظ و همه‌ی خانه‌های صاحب ارجاع و پارامترها رها می‌شوند
    fn drop_frame(&mut self, params: &[(i32, Type)]) {
        let mut all: Vec<(i32, Type)> = self.f.owned.clone();
        for p in params {
            if is_obj(&p.1) {
                all.push(p.clone());
            }
        }
        if all.is_empty() {
            return;
        }
        self.a.push_rax();
        for (off, _) in all {
            self.a.ld(RDI, RBP, off);
            self.call_drop();
        }
        self.a.pop_rax();
    }

    /// rc++ روی شیء در rax (اگر نوعش شیء است)
    fn bump(&mut self, t: &Type) {
        if !is_obj(t) {
            return;
        }
        let skip = self.a.new_label();
        self.a.test_rax_rax();
        self.a.jcc(JE, skip);
        self.a.incm(RAX, 0);
        self.a.bind(skip);
    }

    /// مقداری که در جایی ذخیره می‌شود (متغیر، آرگومان، عضو مجموعه، بازگشت)
    fn value(&mut self, e: &Expr, want: Option<&Type>) -> R<Type> {
        self.expr(e, want)
    }

    /// rax = نشانی خانه‌ای که مقدار مکان در آن است؛ همه‌ی ظرف‌های مسیر یکتا (کپی هنگام نوشتن) می‌شوند.
    /// `insert`: کلید ناموجود Map در گام آخر ساخته شود (برای انتساب)
    fn place(&mut self, e: &Expr, insert: bool) -> R<Type> {
        match e {
            Expr::Var(n, _) => {
                if let Some((off, t)) = self.lookup(n) {
                    self.a.lea(RAX, RBP, off);
                    return Ok(t);
                }
                if let Some((off, t)) = self.globals.get(n).cloned() {
                    self.a.mov_data(RAX, off);
                    return Ok(t);
                }
                internal("متغیر پیدا نشد")
            }
            Expr::Field(b, f, line) => {
                self.set_line(*line);
                let bt = self.place(b, false)?;
                self.make_unique(&bt);
                let (_, fs) = match self.struct_fields(&bt) {
                    Some(x) => x,
                    None => return internal("نوع‌های ناسازگار (خطای داخلی)"),
                };
                let i = match fs.iter().position(|x| &x.0 == f) {
                    Some(i) => i,
                    None => return internal("نوع‌های ناسازگار (خطای داخلی)"),
                };
                self.a.lea(RAX, RAX, 24 + 8 * i as i32);
                Ok(fs[i].1.clone())
            }
            Expr::Index(b, ix, line) => {
                self.set_line(*line);
                let bt = self.place(b, false)?;
                self.make_unique(&bt);
                self.a.push_rax();
                match bt.clone() {
                    Type::Array(et) => {
                        self.expr(ix, Some(&Type::Int))?;
                        self.a.mov(RSI, RAX);
                        self.a.pop(RDI);
                        self.index_check(RDI, RSI, false)?;
                        self.a.ld(RDX, RDI, 32);
                        self.a.leax(RAX, RDX, RSI, 0);
                        Ok(*et)
                    }
                    Type::Map(k, v) => {
                        self.expr(ix, Some(&k))?;
                        self.a.push_rax();
                        self.a.ld(RDI, RSP, 8);
                        self.a.ld(RSI, RSP, 0);
                        self.a.movi(RDX, insert as i64);
                        let ms = self.rt.map_slot;
                        self.a.call(ms);
                        self.key_check(&k)?;
                        self.a.add_rsp_imm32(16);
                        Ok(*v)
                    }
                    _ => internal("نوع‌های ناسازگار (خطای داخلی)"),
                }
            }
            _ => internal("نوع‌های ناسازگار (خطای داخلی)"),
        }
    }

    /// rax = نشانی خانه؛ اگر شیء درون آن مشترک است کپی می‌شود. خروجی: rax = شیء یکتا
    fn make_unique(&mut self, t: &Type) {
        let copy = match t {
            Type::Array(_) | Type::Map(..) => self.rt.seq_copy,
            _ if is_obj(t) => self.rt.obj_copy,
            _ => {
                self.a.ld(RAX, RAX, 0);
                return;
            }
        };
        let done = self.a.new_label();
        self.a.mov(RCX, RAX);
        self.a.ld(RAX, RCX, 0);
        self.a.ld(RDX, RAX, 0);
        self.a.cmpi(RDX, 1);
        self.a.jcc(JBE, done);
        self.a.push(RCX);
        self.a.push_rax();
        self.a.mov(RDI, RAX);
        self.a.call(copy);
        // نسخه‌ی قدیمی یک صاحب کمتر دارد (هنوز صاحب دیگری دارد، پس صفر نمی‌شود)
        self.a.pop(RCX);
        self.a.ld(RDX, RCX, 0);
        self.a.subi(RDX, 1);
        self.a.st(RCX, 0, RDX);
        self.a.pop(RCX);
        self.a.st(RCX, 0, RAX);
        self.a.bind(done);
    }

    /// بررسی محدوده: arr در `arr`، اندیس در `idx`. `incl`: اندیس = طول هم مجاز است (insert)
    fn index_check(&mut self, arr: u8, idx: u8, incl: bool) -> R<()> {
        let ok = self.a.new_label();
        self.a.ld(RDX, arr, 16);
        self.a.cmp(idx, RDX);
        self.a.jcc(if incl { JBE } else { JB }, ok);
        // اندیس و طول برای پیام خطا
        self.a.push(idx);
        self.a.push(RDX);
        self.call_pushed("__index_fail", &[Type::Int, Type::Int])?;
        self.a.bind(ok);
        Ok(())
    }

    /// بعد از map_slot: اگر rax صفر است، خطای «کلید در Map نیست» (کلید در [rsp])
    fn key_check(&mut self, k: &Type) -> R<()> {
        let ok = self.a.new_label();
        self.a.test_rax_rax();
        self.a.jcc(JNE, ok);
        self.a.ld(RAX, RSP, 0);
        self.a.push_rax();
        self.call_pushed("__key_fail", std::slice::from_ref(k))?;
        self.a.bind(ok);
        Ok(())
    }

    // ---------------- ساخت شیء ----------------

    /// مقدارهای push‌شده را در شیء تازه می‌گذارد. words: نوع کلمه‌ها پس از `tag` (اگر هست)
    fn build_obj(&mut self, tag: Option<i64>, types: &[Type]) {
        let first = tag.is_some() as usize;
        let n = types.len() + first;
        self.a.movi(RDI, n as i64);
        self.a.movi(RSI, Self::mask_of(types, first));
        let on = self.rt.obj_new;
        self.a.call(on);
        if let Some(t) = tag {
            self.a.movi(RCX, t);
            self.a.st(RAX, 24, RCX);
        }
        for i in (0..types.len()).rev() {
            self.a.pop(RCX);
            self.a.st(RAX, 24 + 8 * (i + first) as i32, RCX);
        }
    }

    /// آرگومان‌های نام‌دار را به ترتیب نام‌ها می‌چیند
    fn order<'e>(names: &[String], args: &'e [(Option<String>, Expr)]) -> R<Vec<&'e Expr>> {
        let mut out: Vec<Option<&Expr>> = vec![None; names.len()];
        for (pos, (n, e)) in args.iter().enumerate() {
            let i = match n {
                Some(n) => match names.iter().position(|x| x == n) {
                    Some(i) => i,
                    None => return internal("نوع‌های ناسازگار (خطای داخلی)"),
                },
                None => pos,
            };
            if i < out.len() {
                out[i] = Some(e);
            }
        }
        out.into_iter().map(|x| x.ok_or_else(|| format!("خطای داخلی کدساز: {}", "نوع‌های ناسازگار (خطای داخلی)"))).collect()
    }

    fn construct_struct(&mut self, name: &str, args: &[(Option<String>, Expr)], want: Option<&Type>) -> R<Type> {
        let d = self.structs[name].clone();
        let names: Vec<String> = d.fields.iter().map(|f| f.0.clone()).collect();
        let exprs = Self::order(&names, args)?;
        let mut s: HashMap<String, Type> = HashMap::new();
        if let Some(Type::App(_, xs)) = want {
            for (p, x) in d.type_params.iter().zip(xs) {
                if !is_unknown(x) {
                    s.insert(p.clone(), x.clone());
                }
            }
        }
        let mut types = Vec::new();
        for (i, e) in exprs.iter().enumerate() {
            let ft = erase(&apply(&d.fields[i].1, &s), &d.type_params);
            let t = self.value(e, Some(&ft))?;
            unify(&d.fields[i].1, &t, &d.type_params, &mut s);
            self.a.push_rax();
            types.push(merge(&ft, &t));
        }
        self.build_obj(None, &types);
        Ok(if d.type_params.is_empty() {
            Type::Named(name.to_string())
        } else {
            Type::App(name.to_string(), d.type_params.iter().map(|p| s.get(p).cloned().unwrap_or_else(unknown)).collect())
        })
    }

    fn construct_variant(&mut self, et: &Type, variant: &str, args: &[(Option<String>, Expr)]) -> R<Type> {
        let vs = match self.variants(et) {
            Some(v) => v,
            None => return internal("نوع‌های ناسازگار (خطای داخلی)"),
        };
        let tag = match vs.iter().position(|v| v.0 == variant) {
            Some(t) => t,
            None => return internal("نوع‌های ناسازگار (خطای داخلی)"),
        };
        let names: Vec<String> = vs[tag].1.iter().map(|f| f.0.clone()).collect();
        let exprs = Self::order(&names, args)?;
        let mut types = Vec::new();
        for (i, e) in exprs.iter().enumerate() {
            let ft = vs[tag].1[i].1.clone();
            let t = self.value(e, Some(&ft))?;
            self.a.push_rax();
            types.push(merge(&ft, &t));
        }
        self.build_obj(Some(tag as i64), &types);
        // نوع کامل Option/Result از مقدار درون آن
        Ok(match (et, variant) {
            (Type::Option(x), "Some") => Type::Option(Box::new(merge(x, &types[0]))),
            (Type::Result(x, e), "Ok") => Type::Result(Box::new(merge(x, &types[0])), e.clone()),
            (Type::Result(x, e), "Err") => Type::Result(x.clone(), Box::new(merge(e, &types[0]))),
            _ => et.clone(),
        })
    }

    fn new_seq(&mut self, cap: i64, flags: i64) {
        self.a.movi(RDI, cap);
        self.a.movi(RSI, flags);
        let l = self.rt.seq_new;
        self.a.call(l);
    }

    // ---------------- عبارت‌ها ----------------

    fn expr(&mut self, e: &Expr, want: Option<&Type>) -> R<Type> {
        match e {
            Expr::Int(v) => {
                self.a.mov_rax_imm64(*v as u64);
                Ok(Type::Int)
            }
            Expr::Float(f) => {
                self.a.mov_rax_imm64(f.to_bits());
                Ok(Type::Float)
            }
            Expr::Bool(b) => {
                self.a.mov_rax_imm64(*b as u64);
                Ok(Type::Bool)
            }
            Expr::Str(s) => {
                let off = self.intern(s);
                self.a.mov_rax_data(off);
                Ok(Type::Str)
            }
            Expr::Var(name, line) => {
                self.set_line(*line);
                if let Some((off, t)) = self.lookup(name) {
                    self.a.load_rax_rbp(off);
                    if is_obj(&t) && self.moves.contains(&(e as *const Expr as usize)) {
                        // آخرین استفاده: ارجاع منتقل می‌شود و خانه خالی می‌ماند
                        self.a.mov(RCX, RAX);
                        self.a.xor(RAX, RAX);
                        self.a.store_rbp_rax(off);
                        self.a.mov(RAX, RCX);
                    } else {
                        self.bump(&t);
                    }
                    return Ok(t);
                }
                if let Some((off, t)) = self.globals.get(name).cloned() {
                    self.a.mov_data(RCX, off);
                    self.a.ld(RAX, RCX, 0);
                    self.bump(&t);
                    return Ok(t);
                }
                if name == "None" {
                    let ot = match want {
                        Some(t @ Type::Option(_)) => t.clone(),
                        _ => Type::Option(Box::new(unknown())),
                    };
                    self.build_obj(Some(0), &[]);
                    return Ok(ot);
                }
                if self.funcs.contains_key(name) {
                    return self.fn_value(name);
                }
                unsup(FNVAL)
            }
            Expr::Unary(op, x, line) => {
                self.set_line(*line);
                let t = self.expr(x, want)?;
                match (*op, &t) {
                    (UnOp::Neg, Type::Int) => {
                        self.a.neg_rax();
                        let l = self.err_label("سرریز عدد صحیح");
                        self.a.jcc(JO, l);
                    }
                    (UnOp::Neg, Type::Float) => {
                        self.a.movi(RCX, i64::MIN);
                        self.a.xor(RAX, RCX);
                    }
                    (UnOp::Not, Type::Bool) => self.a.xor_rax_1(),
                    (UnOp::BitNot, Type::Int) => {
                        self.a.movi(RCX, -1);
                        self.a.xor(RAX, RCX);
                    }
                    _ => return internal("عملگر یکانی"),
                }
                Ok(t)
            }
            Expr::Binary(op, l, r, line) => self.binary(*op, l, r, *line),
            Expr::Call(name, args, line) => {
                self.set_line(*line);
                let named: Vec<(Option<String>, Expr)> = args.iter().map(|a| (None, a.clone())).collect();
                let n0 = self.clone_marks.len();
                for (o, c) in args.iter().zip(&named) {
                    self.mark_clone(o, &c.1);
                }
                let r = self.call(name, &named, want);
                self.unmark_to(n0);
                r
            }
            Expr::CallNamed(name, args, line) => {
                self.set_line(*line);
                self.call(name, args, want)
            }
            Expr::Array(items, line) => {
                self.set_line(*line);
                let mut et = match want {
                    Some(Type::Array(t)) => (**t).clone(),
                    _ => unknown(),
                };
                self.new_seq((items.len() as i64).max(4), 0);
                self.a.push_rax();
                for (i, it) in items.iter().enumerate() {
                    let t = self.value(it, Some(&et))?;
                    et = merge(&et, &t);
                    self.a.ld(RCX, RSP, 0);
                    self.a.ld(RCX, RCX, 32);
                    self.a.st(RCX, 8 * i as i32, RAX);
                }
                self.a.pop_rax();
                self.a.movi(RCX, items.len() as i64);
                self.a.st(RAX, 16, RCX);
                self.a.movi(RCX, is_obj(&et) as i64 | i64::MIN);
                self.a.st(RAX, 8, RCX);
                Ok(Type::Array(Box::new(et)))
            }
            Expr::MapLit(pairs, line) => {
                self.set_line(*line);
                let (mut kt, mut vt) = match want {
                    Some(Type::Map(k, v)) => ((**k).clone(), (**v).clone()),
                    _ => (unknown(), unknown()),
                };
                let flags = |k: &Type, v: &Type| 4 | (is_obj(v) as i64) | (((*k == Type::Str) as i64) << 1);
                self.new_seq(4, flags(&kt, &vt));
                self.a.push_rax();
                for (k, v) in pairs {
                    let t = self.expr(k, Some(&kt))?;
                    kt = merge(&kt, &t);
                    self.a.push_rax();
                    let t = self.value(v, Some(&vt))?;
                    vt = merge(&vt, &t);
                    self.a.push_rax();
                    // پرچم‌ها با نوع‌های معلوم‌شده
                    self.a.ld(RDI, RSP, 16);
                    self.a.movi(RCX, flags(&kt, &vt) | i64::MIN);
                    self.a.st(RDI, 8, RCX);
                    self.a.ld(RSI, RSP, 8);
                    self.a.movi(RDX, 1);
                    let ms = self.rt.map_slot;
                    self.a.call(ms);
                    if is_obj(&vt) {
                        self.a.push_rax();
                        self.a.ld(RDI, RAX, 0);
                        self.call_drop();
                        self.a.pop_rax();
                    }
                    self.a.pop(RCX);
                    self.a.st(RAX, 0, RCX);
                    self.a.pop(RCX);
                }
                self.a.pop_rax();
                Ok(Type::Map(Box::new(kt), Box::new(vt)))
            }
            Expr::Index(b, ix, line) => {
                self.set_line(*line);
                let bt = self.expr(b, None)?;
                self.a.push_rax();
                match bt {
                    Type::Array(et) => {
                        self.expr(ix, Some(&Type::Int))?;
                        self.a.mov(RSI, RAX);
                        self.a.ld(RDI, RSP, 0);
                        self.index_check(RDI, RSI, false)?;
                        self.a.ld(RDX, RDI, 32);
                        self.a.ldx(RAX, RDX, RSI, 0);
                        self.bump(&et);
                        self.drop_under(&Type::Array(et.clone()));
                        Ok(*et)
                    }
                    Type::Map(k, v) => {
                        self.expr(ix, Some(&k))?;
                        self.a.push_rax();
                        self.a.ld(RDI, RSP, 8);
                        self.a.ld(RSI, RSP, 0);
                        self.a.xor(RDX, RDX);
                        let ms = self.rt.map_slot;
                        self.a.call(ms);
                        self.key_check(&k)?;
                        self.a.add_rsp_imm32(8);
                        self.a.ld(RAX, RAX, 0);
                        self.bump(&v);
                        self.drop_under(&Type::Map(k.clone(), v.clone()));
                        Ok(*v)
                    }
                    _ => unsup(COMPOSITE),
                }
            }
            Expr::Field(b, f, line) => {
                self.set_line(*line);
                if let Expr::Var(n, _) = &**b {
                    if self.enums.contains_key(n) && !self.is_local_or_global(n) {
                        return self.construct_variant(&Type::Named(n.clone()), f, &[]);
                    }
                }
                let bt = self.expr(b, None)?;
                let (_, fs) = match self.struct_fields(&bt) {
                    Some(x) => x,
                    None => return internal("نوع‌های ناسازگار (خطای داخلی)"),
                };
                let i = match fs.iter().position(|x| &x.0 == f) {
                    Some(i) => i,
                    None => return internal("نوع‌های ناسازگار (خطای داخلی)"),
                };
                self.a.push_rax();
                self.a.ld(RAX, RAX, 24 + 8 * i as i32);
                self.bump(&fs[i].1);
                self.drop_under(&bt);
                Ok(fs[i].1.clone())
            }
            Expr::Method(recv, m, args, line) => {
                self.set_line(*line);
                self.method(recv, m, args, want)
            }
            Expr::Lambda(params, body, line) => {
                self.set_line(*line);
                self.lambda(params, body, want)
            }
            Expr::Try(x, line) => {
                self.set_line(*line);
                let t = self.expr(x, None)?;
                let (inner, bad_tag) = match &t {
                    Type::Option(v) => ((**v).clone(), 0),
                    Type::Result(v, _) => ((**v).clone(), 1),
                    _ => return internal("نوع‌های ناسازگار (خطای داخلی)"),
                };
                let ok = self.a.new_label();
                self.a.ld(RCX, RAX, 24);
                self.a.cmpi(RCX, bad_tag);
                self.a.jcc(JNE, ok);
                // None یا Err همان‌طور به فراخواننده برمی‌گردد (ارجاع مال ما بود و منتقل می‌شود)
                let ep = self.f.epilogue;
                self.a.jmp(ep);
                self.a.bind(ok);
                self.a.push_rax();
                self.a.ld(RAX, RAX, 32);
                self.bump(&inner);
                self.drop_under(&t);
                Ok(inner)
            }
        }
    }

    fn gen_divrem(&mut self, is_rem: bool) {
        let l_div0 = self.err_label(if is_rem { "باقی‌مانده‌ی تقسیم بر صفر" } else { "تقسیم بر صفر" });
        let l_ovf = self.err_label("سرریز عدد صحیح");
        self.a.test_rcx_rcx();
        self.a.jcc(JE, l_div0);
        let neg1 = self.a.new_label();
        let done = self.a.new_label();
        self.a.cmp_rcx_m1();
        self.a.jcc(JE, neg1);
        self.a.cqo();
        self.a.idiv_rcx();
        if is_rem {
            self.a.mov_rax_rdx();
        }
        self.a.jmp(done);
        self.a.bind(neg1);
        if is_rem {
            self.a.xor_eax_eax();
        } else {
            self.a.neg_rax();
            self.a.jcc(JO, l_ovf);
        }
        self.a.bind(done);
    }

    fn binary(&mut self, op: BinOp, l: &Expr, r: &Expr, line: usize) -> R<Type> {
        self.set_line(line);
        if op == B::And || op == B::Or {
            let end = self.a.new_label();
            self.expr(l, Some(&Type::Bool))?;
            self.a.test_rax_rax();
            self.a.jcc(if op == B::And { JE } else { JNE }, end);
            self.expr(r, Some(&Type::Bool))?;
            self.a.bind(end);
            return Ok(Type::Bool);
        }
        let t = self.expr(l, None)?;
        self.a.push_rax();
        let t2 = self.expr(r, Some(&t))?;
        let t = merge(&t, &t2);
        self.set_line(line);
        self.a.mov_rcx_rax();
        self.a.pop_rax();
        let cmp = matches!(op, B::Eq | B::Ne | B::Lt | B::Le | B::Gt | B::Ge);
        match &t {
            Type::Int | Type::Bool => match op {
                B::Add | B::Sub | B::Mul => {
                    match op {
                        B::Add => self.a.add_rax_rcx(),
                        B::Sub => self.a.sub_rax_rcx(),
                        _ => self.a.imul_rax_rcx(),
                    }
                    let l = self.err_label("سرریز عدد صحیح");
                    self.a.jcc(JO, l);
                    Ok(Type::Int)
                }
                B::Div => {
                    self.gen_divrem(false);
                    Ok(Type::Int)
                }
                B::Rem => {
                    self.gen_divrem(true);
                    Ok(Type::Int)
                }
                B::BitAnd | B::BitOr | B::BitXor => {
                    match op {
                        B::BitAnd => self.a.and(RAX, RCX),
                        B::BitOr => self.a.or(RAX, RCX),
                        _ => self.a.xor(RAX, RCX),
                    }
                    Ok(Type::Int)
                }
                B::Shl | B::Shr => {
                    // شمار بیرون از ۰..۶۳: همان خطای مفسر
                    let ok = self.a.new_label();
                    self.a.cmpi(RCX, 63);
                    self.a.jcc(JBE, ok);
                    self.a.push(RCX);
                    self.call_pushed("__shift_fail", &[Type::Int])?;
                    self.a.bind(ok);
                    if op == B::Shl {
                        self.a.shl_cl(RAX);
                    } else {
                        self.a.sar_cl(RAX);
                    }
                    Ok(Type::Int)
                }
                _ if cmp => {
                    self.a.cmp_rax_rcx();
                    self.a.setcc(cc_for(op));
                    Ok(Type::Bool)
                }
                _ => internal("عملگر دودویی Int"),
            },
            Type::Float => {
                self.a.movq_xr(0, RAX);
                self.a.movq_xr(1, RCX);
                match op {
                    B::Add | B::Sub | B::Mul | B::Div => {
                        let code = match op {
                            B::Add => 0x58,
                            B::Sub => 0x5C,
                            B::Mul => 0x59,
                            _ => 0x5E,
                        };
                        self.a.sd(code, 0, 1);
                        self.a.movq_rx(RAX, 0);
                        Ok(Type::Float)
                    }
                    B::Eq | B::Ne => {
                        self.a.ucomisd(0, 1);
                        if op == B::Eq {
                            self.a.raw(&[0x0F, SETE, 0xC0, 0x0F, SETNP, 0xC1, 0x20, 0xC8]); // sete al; setnp cl; and al, cl
                        } else {
                            self.a.raw(&[0x0F, SETNE, 0xC0, 0x0F, SETP, 0xC1, 0x08, 0xC8]); // setne al; setp cl; or al, cl
                        }
                        self.a.raw(&[0x0F, 0xB6, 0xC0]);
                        Ok(Type::Bool)
                    }
                    B::Gt | B::Ge => {
                        self.a.ucomisd(0, 1);
                        self.a.setcc(if op == B::Gt { SETA } else { SETAE });
                        Ok(Type::Bool)
                    }
                    B::Lt | B::Le => {
                        self.a.ucomisd(1, 0);
                        self.a.setcc(if op == B::Lt { SETA } else { SETAE });
                        Ok(Type::Bool)
                    }
                    B::Rem => {
                        // باقی‌مانده‌ی دقیق با fprem در x87 (مثل fmod)
                        self.a.push(RCX);
                        self.a.push_rax();
                        self.a.raw(&[0xDD, 0x44, 0x24, 0x08]); // fld qword [rsp+8]  (y)
                        self.a.raw(&[0xDD, 0x04, 0x24]); // fld qword [rsp]    (x)
                        let lp = self.a.new_label();
                        self.a.bind(lp);
                        self.a.raw(&[0xD9, 0xF8]); // fprem
                        self.a.raw(&[0xDF, 0xE0]); // fnstsw ax
                        self.a.raw(&[0xF6, 0xC4, 0x04]); // test ah, 4 (C2: ناتمام)
                        self.a.jcc(JNE, lp);
                        self.a.raw(&[0xDD, 0x1C, 0x24]); // fstp qword [rsp]
                        self.a.raw(&[0xDD, 0xD8]); // fstp st0
                        self.a.pop_rax();
                        self.a.pop(RCX);
                        Ok(Type::Float)
                    }
                    _ => internal("نوع‌های ناسازگار (خطای داخلی)"),
                }
            }
            Type::Str => match op {
                B::Add => {
                    let lc = self.rt.str_concat;
                    self.a.call(lc);
                    Ok(Type::Str)
                }
                B::Eq | B::Ne => {
                    let le = self.rt.str_eq;
                    self.a.call(le);
                    if op == B::Ne {
                        self.a.xor_rax_1();
                    }
                    Ok(Type::Bool)
                }
                _ if cmp => {
                    let lc = self.rt.str_cmp;
                    self.a.call(lc);
                    self.a.xor(RCX, RCX);
                    self.a.cmp_rax_rcx();
                    self.a.setcc(cc_for(op));
                    Ok(Type::Bool)
                }
                _ => internal("نوع‌های ناسازگار (خطای داخلی)"),
            },
            Type::Array(_) if op == B::Add => {
                self.a.push_rax();
                self.a.push(RCX);
                self.call_pushed("__list_concat", &[t.clone(), t.clone()])
            }
            Type::Unit if cmp => {
                self.a.movi(RAX, (op == B::Eq) as i64);
                Ok(Type::Bool)
            }
            _ if op == B::Eq || op == B::Ne => {
                self.eq_composite(&t)?;
                if op == B::Ne {
                    self.a.xor_rax_1();
                }
                Ok(Type::Bool)
            }
            _ => internal("نوع‌های ناسازگار (خطای داخلی)"),
        }
    }

    /// rax = a، rcx = b از نوع مرکب t  ->  rax = برابری ساختاری
    fn eq_composite(&mut self, t: &Type) -> R<()> {
        self.a.push_rax();
        self.a.push(RCX);
        let name = match t {
            Type::Array(_) => "__list_eq".to_string(),
            Type::Map(..) => "__map_eq".to_string(),
            Type::Func(..) => {
                // یک شیء (کپی‌های یک بستار) یا دو تابع نام‌دار با یک نام
                self.a.pop(RCX);
                self.a.pop_rax();
                let yes = self.a.new_label();
                let no = self.a.new_label();
                let done = self.a.new_label();
                self.a.cmp(RAX, RCX);
                self.a.jcc(JE, yes);
                self.a.ld(RDX, RAX, 8);
                self.a.ld(RSI, RCX, 8);
                self.a.and(RDX, RSI);
                self.a.movi(RSI, 1 << 62);
                self.a.test(RDX, RSI);
                self.a.jcc(JE, no);
                self.a.ld(RDX, RAX, 32);
                self.a.ld(RSI, RCX, 32);
                self.a.cmp(RDX, RSI);
                self.a.jcc(JE, yes);
                self.a.bind(no);
                self.a.xor(RAX, RAX);
                self.a.jmp(done);
                self.a.bind(yes);
                self.a.movi(RAX, 1);
                self.a.bind(done);
                return Ok(());
            }
            _ if is_unknown(t) => {
                self.a.pop(RCX);
                self.a.pop_rax();
                self.a.cmp_rax_rcx();
                self.a.setcc(SETE);
                return Ok(());
            }
            _ => self.synth_eq(t)?,
        };
        self.call_pushed(&name, &[t.clone(), t.clone()])?;
        Ok(())
    }

    // ---------------- نمایش ----------------

    /// rax (نوع t) -> rax رشته‌ی نمایش (مثل print)
    fn to_display(&mut self, t: &Type) -> R<()> {
        match t {
            Type::Str => Ok(()),
            Type::Int => {
                let l = self.rt.int_to_str;
                self.a.call(l);
                Ok(())
            }
            Type::Bool => {
                let l = self.rt.bool_str;
                self.a.call(l);
                Ok(())
            }
            Type::Float => self.call_rax("__fmt_float", t).map(|_| ()),
            Type::Unit => {
                let o = self.intern("()");
                self.a.mov_data(RAX, o);
                Ok(())
            }
            _ => self.to_repr(t),
        }
    }

    /// rax -> rax نمایش درون مجموعه‌ها (رشته با نقل‌قول)
    fn to_repr(&mut self, t: &Type) -> R<()> {
        match t {
            Type::Str => self.call_rax("__repr_str", t).map(|_| ()),
            Type::Int | Type::Bool | Type::Float | Type::Unit => self.to_display(t),
            Type::Array(_) => self.call_rax("__repr_list", t).map(|_| ()),
            Type::Map(..) => self.call_rax("__repr_map", t).map(|_| ()),
            Type::Func(..) => {
                self.a.ld(RAX, RAX, 32);
                Ok(())
            }
            // نوع نامعلوم فقط در کدی می‌آید که اجرا نمی‌شود (مثلاً عضوهای فهرست خالی)
            _ if is_unknown(t) => self.to_display(&Type::Int),
            _ => {
                let name = self.synth_repr(t)?;
                self.call_rax(&name, t).map(|_| ())
            }
        }
    }

    /// تابع ساختگی نمایش struct/enum (درخت نحو ققنوس که با همین backend کامپایل می‌شود)
    fn synth_repr(&mut self, t: &Type) -> R<String> {
        let name = format!("__repr#{}", t.name());
        if self.funcs.contains_key(&name) {
            return Ok(name);
        }
        let s = |x: &str| Expr::Str(x.to_string());
        let add = |a: Expr, b: Expr| Expr::Binary(B::Add, Box::new(a), Box::new(b), 0);
        let rep = |e: Expr| Expr::Call("__repr".into(), vec![e], 0);
        let v = || Expr::Var("v".into(), 0);
        let body = if let Some((sname, fs)) = self.struct_fields(t) {
            let mut e = s(&format!("{}(", sname));
            for (i, (fname, _)) in fs.iter().enumerate() {
                let sep = if i > 0 { ", " } else { "" };
                e = add(e, s(&format!("{}{}: ", sep, fname)));
                e = add(e, rep(Expr::Field(Box::new(v()), fname.clone(), 0)));
            }
            vec![Stmt::Return(Some(add(e, s(")"))), 0)]
        } else if let Some(vs) = self.variants(t) {
            let mut arms = Vec::new();
            for (vname, fs) in &vs {
                let binds: Vec<String> = (0..fs.len()).map(|i| format!("a{}", i)).collect();
                let e = if fs.is_empty() {
                    s(vname)
                } else {
                    let special = matches!(vname.as_str(), "Some" | "Ok" | "Err") && fs.len() == 1;
                    let mut e = s(&format!("{}(", vname));
                    for (i, (fname, _)) in fs.iter().enumerate() {
                        let sep = if i > 0 { ", " } else { "" };
                        if !special {
                            e = add(e, s(&format!("{}{}: ", sep, fname)));
                        }
                        e = add(e, rep(Expr::Var(binds[i].clone(), 0)));
                    }
                    add(e, s(")"))
                };
                arms.push(Arm { pat: Pattern::Variant(vname.clone(), binds), body: vec![Stmt::Return(Some(e), 0)], line: 0 });
            }
            vec![Stmt::Match { subject: v(), arms, line: 0 }, Stmt::Return(Some(s("")), 0)]
        } else {
            return internal("نوع‌های ناسازگار (خطای داخلی)");
        };
        self.funcs.insert(
            name.clone(),
            Func {
                name: name.clone(),
                type_params: vec![],
                params: vec![Param { name: "v".into(), ty: t.clone() }],
                ret: Type::Str,
                body,
                line: self.line,
            },
        );
        self.prelude.insert(name.clone());
        Ok(name)
    }

    /// تابع ساختگی برابری ساختاری struct/enum
    fn synth_eq(&mut self, t: &Type) -> R<String> {
        let name = format!("__eq#{}", t.name());
        if self.funcs.contains_key(&name) {
            return Ok(name);
        }
        let var = |x: &str| Expr::Var(x.to_string(), 0);
        let eq = |a: Expr, b: Expr| Expr::Binary(B::Eq, Box::new(a), Box::new(b), 0);
        let and = |a: Expr, b: Expr| Expr::Binary(B::And, Box::new(a), Box::new(b), 0);
        let ret = |e: Expr| Stmt::Return(Some(e), 0);
        let body = if let Some((_, fs)) = self.struct_fields(t) {
            let mut e = Expr::Bool(true);
            for (f, _) in &fs {
                let c = eq(Expr::Field(Box::new(var("a")), f.clone(), 0), Expr::Field(Box::new(var("b")), f.clone(), 0));
                e = if matches!(e, Expr::Bool(true)) { c } else { and(e, c) };
            }
            vec![ret(e)]
        } else if let Some(vs) = self.variants(t) {
            let mut arms = Vec::new();
            for (vname, fs) in &vs {
                let xa: Vec<String> = (0..fs.len()).map(|i| format!("x{}", i)).collect();
                let ya: Vec<String> = (0..fs.len()).map(|i| format!("y{}", i)).collect();
                let mut e = Expr::Bool(true);
                for i in 0..fs.len() {
                    let c = eq(var(&xa[i]), var(&ya[i]));
                    e = if matches!(e, Expr::Bool(true)) { c } else { and(e, c) };
                }
                let inner = Stmt::Match {
                    subject: var("b"),
                    arms: vec![
                        Arm { pat: Pattern::Variant(vname.clone(), ya), body: vec![ret(e)], line: 0 },
                        Arm { pat: Pattern::Wild, body: vec![ret(Expr::Bool(false))], line: 0 },
                    ],
                    line: 0,
                };
                arms.push(Arm { pat: Pattern::Variant(vname.clone(), xa), body: vec![inner], line: 0 });
            }
            vec![Stmt::Match { subject: var("a"), arms, line: 0 }, ret(Expr::Bool(false))]
        } else {
            return internal("نوع‌های ناسازگار (خطای داخلی)");
        };
        self.funcs.insert(
            name.clone(),
            Func {
                name: name.clone(),
                type_params: vec![],
                params: vec![Param { name: "a".into(), ty: t.clone() }, Param { name: "b".into(), ty: t.clone() }],
                ret: Type::Bool,
                body,
                line: self.line,
            },
        );
        self.prelude.insert(name.clone());
        Ok(name)
    }

    // ---------------- فراخوانی ----------------

    /// کپی عبارت‌ها نشان «انتقال» اصلشان را می‌گیرند تا موقع رها شدن کپی (unmark_to)
    fn mark_clone(&mut self, o: &Expr, c: &Expr) {
        match (o, c) {
            (Expr::Var(..), Expr::Var(..)) => {
                if self.moves.contains(&(o as *const Expr as usize)) {
                    let p = c as *const Expr as usize;
                    self.moves.insert(p);
                    self.clone_marks.push(p);
                }
            }
            (Expr::Unary(_, a, _), Expr::Unary(_, b, _))
            | (Expr::Try(a, _), Expr::Try(b, _))
            | (Expr::Field(a, _, _), Expr::Field(b, _, _)) => self.mark_clone(a, b),
            (Expr::Binary(_, a, x, _), Expr::Binary(_, b, y, _)) | (Expr::Index(a, x, _), Expr::Index(b, y, _)) => {
                self.mark_clone(a, b);
                self.mark_clone(x, y);
            }
            (Expr::Call(_, xs, _), Expr::Call(_, ys, _)) | (Expr::Array(xs, _), Expr::Array(ys, _)) => {
                for (a, b) in xs.iter().zip(ys) {
                    self.mark_clone(a, b);
                }
            }
            (Expr::CallNamed(_, xs, _), Expr::CallNamed(_, ys, _)) => {
                for (a, b) in xs.iter().zip(ys) {
                    self.mark_clone(&a.1, &b.1);
                }
            }
            (Expr::Method(a, _, xs, _), Expr::Method(b, _, ys, _)) => {
                self.mark_clone(a, b);
                for (a, b) in xs.iter().zip(ys) {
                    self.mark_clone(&a.1, &b.1);
                }
            }
            (Expr::MapLit(xs, _), Expr::MapLit(ys, _)) => {
                for (a, b) in xs.iter().zip(ys) {
                    self.mark_clone(&a.0, &b.0);
                    self.mark_clone(&a.1, &b.1);
                }
            }
            _ => {}
        }
    }

    fn unmark_to(&mut self, n: usize) {
        for p in self.clone_marks.split_off(n) {
            self.moves.remove(&p);
        }
    }

    fn clone_args(&mut self, args: &[(Option<String>, Expr)]) -> Vec<Expr> {
        let ex: Vec<Expr> = args.iter().map(|a| a.1.clone()).collect();
        for (o, c) in args.iter().zip(&ex) {
            self.mark_clone(&o.1, c);
        }
        ex
    }

    fn clone_refs(&mut self, refs: Vec<&Expr>) -> Vec<Expr> {
        let ex: Vec<Expr> = refs.iter().map(|e| (*e).clone()).collect();
        for (o, c) in refs.iter().zip(&ex) {
            self.mark_clone(o, c);
        }
        ex
    }

    fn call(&mut self, name: &str, args: &[(Option<String>, Expr)], want: Option<&Type>) -> R<Type> {
        let n0 = self.clone_marks.len();
        let r = self.call_in(name, args, want);
        self.unmark_to(n0);
        r
    }

    fn call_in(&mut self, name: &str, args: &[(Option<String>, Expr)], want: Option<&Type>) -> R<Type> {
        // متغیر محلی یا سراسری از نوع تابع
        let local = self.lookup(name);
        let global = if local.is_none() { self.globals.get(name).cloned() } else { None };
        let vt = local.as_ref().map(|x| x.1.clone()).or_else(|| global.as_ref().map(|x| x.1.clone()));
        if let Some(vt) = vt {
            let Type::Func(ps, ret) = vt else { return internal("نوع‌های ناسازگار (خطای داخلی)") };
            let ex = self.clone_args(args);
            for (i, a) in ex.iter().enumerate() {
                let pt = ps.get(i).cloned().unwrap_or_else(unknown);
                self.value(a, Some(&pt))?;
                self.a.push_rax();
            }
            match (&local, &global) {
                (Some((off, _)), _) => self.a.load_rax_rbp(*off),
                (_, Some((go, _))) => {
                    self.a.mov_data(RCX, *go);
                    self.a.ld(RAX, RCX, 0);
                }
                _ => {}
            }
            self.a.incm(RAX, 0);
            self.a.push_rax();
            self.enter(true);
            self.a.call_mem(RAX, 24);
            self.leave(true);
            self.a.add_rsp_imm32(8 * (ex.len() as u32 + 1));
            return Ok(*ret);
        }
        if self.structs.contains_key(name) {
            return self.construct_struct(name, args, want);
        }
        match name {
            "Some" => {
                let t = match want {
                    Some(t @ Type::Option(_)) => t.clone(),
                    _ => Type::Option(Box::new(unknown())),
                };
                return self.construct_variant(&t, "Some", args);
            }
            "Ok" | "Err" => {
                let t = match want {
                    Some(t @ Type::Result(..)) => t.clone(),
                    _ => Type::Result(Box::new(unknown()), Box::new(unknown())),
                };
                return self.construct_variant(&t, name, args);
            }
            _ => {}
        }
        if let Some(f) = self.funcs.get(name).cloned() {
            let names: Vec<String> = f.params.iter().map(|p| p.name.clone()).collect();
            let ex: Vec<Expr> = if args.iter().any(|a| a.0.is_some()) {
                let refs = Self::order(&names, args)?;
                self.clone_refs(refs)
            } else {
                self.clone_args(args)
            };
            return self.call_fn(name, &[], &ex, want);
        }
        let ex = self.clone_args(args);
        self.builtin(name, &ex, want)
    }

    /// تابع داخلی (print، len، str، ... و توابع ذاتی prelude با پیشوند __)
    fn builtin(&mut self, name: &str, args: &[Expr], want: Option<&Type>) -> R<Type> {
        match name {
            "print" => {
                // اول همه‌ی آرگومان‌ها حساب می‌شوند، بعد چاپ (مثل مفسر)
                for a in args {
                    let t = self.expr(a, None)?;
                    self.to_display(&t)?;
                    self.a.push_rax();
                }
                let n = args.len() as i32;
                for i in 0..n {
                    if i > 0 {
                        let l = self.rt.space;
                        self.a.call(l);
                    }
                    self.a.ld(RAX, RSP, 8 * (n - 1 - i));
                    let l = self.rt.print_str;
                    self.a.call(l);
                }
                if n > 0 {
                    self.a.add_rsp_imm32(8 * n as u32);
                }
                let l = self.rt.newline;
                self.a.call(l);
                Ok(Type::Unit)
            }
            "len" => {
                let t = self.expr(&args[0], None)?;
                match t {
                    Type::Str => self.a.load_rax_rax_8(),
                    Type::Array(_) | Type::Map(..) => {
                        self.a.mov(RDI, RAX);
                        let f = self.rt.map_flush_any;
                        self.a.call(f);
                        self.a.push_rax();
                        self.a.ld(RAX, RAX, 16);
                        self.drop_under(&t);
                    }
                    _ => return internal("نوع‌های ناسازگار (خطای داخلی)"),
                }
                Ok(Type::Int)
            }
            "str" | "__display" => {
                let t = self.expr(&args[0], None)?;
                self.to_display(&t)?;
                Ok(Type::Str)
            }
            "__repr" => {
                let t = self.expr(&args[0], None)?;
                self.to_repr(&t)?;
                Ok(Type::Str)
            }
            "int" => {
                let t = self.expr(&args[0], None)?;
                match t {
                    Type::Int | Type::Bool => Ok(Type::Int),
                    Type::Float => self.call_rax("__f2i", &t),
                    Type::Str => self.call_rax("__parse_int", &t),
                    _ => internal("نوع‌های ناسازگار (خطای داخلی)"),
                }
            }
            "float" => {
                let t = self.expr(&args[0], None)?;
                match t {
                    Type::Float => Ok(Type::Float),
                    Type::Int => {
                        self.a.cvtsi2sd(0, RAX);
                        self.a.movq_rx(RAX, 0);
                        Ok(Type::Float)
                    }
                    Type::Str => self.call_rax("__parse_float", &t),
                    _ => internal("نوع‌های ناسازگار (خطای داخلی)"),
                }
            }
            "arg_count" => {
                self.a.mov_data(RAX, self.argv_slot);
                self.a.ld(RAX, RAX, 0);
                self.a.ld(RAX, RAX, 0);
                Ok(Type::Int)
            }
            "arg" => {
                // arg(0) مسیر منبع برنامه است (مثل مفسر)، arg(1) اولین آرگومان کاربر
                self.expr(&args[0], Some(&Type::Int))?;
                let not0 = self.a.new_label();
                let fin = self.a.new_label();
                self.a.test_rax_rax();
                self.a.jcc(JNE, not0);
                let mp = self.main_path.clone();
                let o = self.intern(&mp);
                self.a.mov_data(RAX, o);
                self.a.jmp(fin);
                self.a.bind(not0);
                self.a.mov(RSI, RAX);
                self.a.mov_data(RAX, self.argv_slot);
                self.a.ld(RAX, RAX, 0);
                let empty = self.a.new_label();
                let done = self.a.new_label();
                self.a.ld(RCX, RAX, 0);
                self.a.cmp(RSI, RCX);
                self.a.jcc(JAE, empty);
                self.a.ldx(RDI, RAX, RSI, 8);
                // طول رشته‌ی C
                self.a.mov(RSI, RDI);
                let lp = self.a.new_label();
                let end = self.a.new_label();
                self.a.bind(lp);
                self.a.ldb(RCX, RSI, 0);
                self.a.test(RCX, RCX);
                self.a.jcc(JE, end);
                self.a.addi(RSI, 1);
                self.a.jmp(lp);
                self.a.bind(end);
                self.a.sub(RSI, RDI);
                let sf = self.rt.str_from;
                self.a.call(sf);
                self.a.jmp(done);
                self.a.bind(empty);
                let o = self.intern("");
                self.a.mov_data(RAX, o);
                self.a.bind(done);
                self.a.bind(fin);
                Ok(Type::Str)
            }
            // ---- ذاتی‌های prelude ----
            "__byte" => {
                self.expr(&args[0], None)?;
                self.a.push_rax();
                self.expr(&args[1], Some(&Type::Int))?;
                self.a.pop(RCX);
                self.a.add(RCX, RAX);
                self.a.ldb(RAX, RCX, 16);
                Ok(Type::Int)
            }
            "__blen" => {
                self.expr(&args[0], None)?;
                self.a.ld(RAX, RAX, 0);
                Ok(Type::Int)
            }
            "__sb_new" => {
                self.expr(&args[0], Some(&Type::Int))?;
                self.a.mov(RDI, RAX);
                let l = self.rt.sb_new;
                self.a.call(l);
                Ok(Type::Str)
            }
            "__sb_add" | "__sb_byte" => {
                self.expr(&args[0], None)?;
                self.a.push_rax();
                self.expr(&args[1], None)?;
                self.a.mov(RSI, RAX);
                self.a.pop(RDI);
                let l = if name == "__sb_add" { self.rt.sb_add } else { self.rt.sb_byte };
                self.a.call(l);
                Ok(Type::Str)
            }
            "__str_slice" => {
                // (s، شروع بایتی، تعداد بایت)
                self.expr(&args[0], None)?;
                self.a.push_rax();
                self.expr(&args[1], Some(&Type::Int))?;
                self.a.push_rax();
                self.expr(&args[2], Some(&Type::Int))?;
                self.a.mov(RSI, RAX);
                self.a.pop(RCX);
                self.a.pop(RDI);
                self.a.add(RDI, RCX);
                self.a.addi(RDI, 16);
                let l = self.rt.str_from;
                self.a.call(l);
                Ok(Type::Str)
            }
            "__and" | "__or" | "__xor" | "__shl" | "__shr" => {
                self.expr(&args[0], Some(&Type::Int))?;
                self.a.push_rax();
                self.expr(&args[1], Some(&Type::Int))?;
                self.a.mov(RCX, RAX);
                self.a.pop_rax();
                match name {
                    "__and" => self.a.and(RAX, RCX),
                    "__or" => self.a.or(RAX, RCX),
                    "__xor" => self.a.xor(RAX, RCX),
                    "__shl" => self.a.shl_cl(RAX),
                    _ => self.a.shr_cl(RAX),
                }
                Ok(Type::Int)
            }
            "__f32" | "__sqrt" => {
                // __f32: گرد کردن به float ۳۲ بیتی (برای شبیه‌سازی دقیق حساب f32)؛ __sqrt: ریشه‌ی دوم
                self.expr(&args[0], Some(&Type::Float))?;
                self.a.movq_xr(0, RAX);
                if name == "__f32" {
                    self.a.raw(&[0xF2, 0x0F, 0x5A, 0xC0]); // cvtsd2ss xmm0, xmm0
                    self.a.raw(&[0xF3, 0x0F, 0x5A, 0xC0]); // cvtss2sd xmm0, xmm0
                } else {
                    self.a.sd(0x51, 0, 0); // sqrtsd xmm0, xmm0
                }
                self.a.movq_rx(RAX, 0);
                Ok(Type::Float)
            }
            "__peek32" => {
                self.expr(&args[0], Some(&Type::Int))?;
                self.a.raw(&[0x8B, 0x00]); // mov eax, [rax] (صفرگستر)
                Ok(Type::Int)
            }
            "__poke32" => {
                self.expr(&args[0], Some(&Type::Int))?;
                self.a.push_rax();
                self.expr(&args[1], Some(&Type::Int))?;
                self.a.pop(RCX);
                self.a.raw(&[0x89, 0x01]); // mov [rcx], eax
                Ok(Type::Unit)
            }
            "__memcpy" | "__fill32" => {
                // __memcpy(مقصد، مبدأ، بایت) ؛ __fill32(مقصد، مقدار، تعداد کلمه‌ی ۴ بایتی)
                for a in args {
                    self.expr(a, Some(&Type::Int))?;
                    self.a.push_rax();
                }
                self.a.pop(RCX);
                if name == "__memcpy" {
                    self.a.pop(RSI);
                    self.a.pop(RDI);
                    self.a.rep_movsb();
                } else {
                    self.a.pop_rax();
                    self.a.pop(RDI);
                    self.a.raw(&[0xF3, 0xAB]); // rep stosd
                }
                Ok(Type::Unit)
            }
            "__set_depth_max" => {
                self.expr(&args[0], Some(&Type::Int))?;
                self.a.st(R15, gc::M_DEPTH_MAX, RAX);
                Ok(Type::Unit)
            }
            "__syscall" => {
                // (شماره، شش آرگومان)
                for a in args {
                    self.expr(a, None)?;
                    self.a.push_rax();
                }
                for r in [R9, R8, R10, RDX, RSI, RDI, RAX] {
                    self.a.pop(r);
                }
                self.a.syscall();
                Ok(Type::Int)
            }
            "__ptr" => {
                // نشانی بایت‌های رشته
                self.expr(&args[0], None)?;
                self.a.addi(RAX, 16);
                Ok(Type::Int)
            }
            "__peek" | "__peekb" => {
                self.expr(&args[0], Some(&Type::Int))?;
                if name == "__peek" {
                    self.a.ld(RAX, RAX, 0);
                } else {
                    self.a.ldb(RAX, RAX, 0);
                }
                Ok(Type::Int)
            }
            "__poke" | "__pokeb" => {
                self.expr(&args[0], Some(&Type::Int))?;
                self.a.push_rax();
                self.expr(&args[1], Some(&Type::Int))?;
                self.a.pop(RCX);
                if name == "__poke" {
                    self.a.st(RCX, 0, RAX);
                } else {
                    self.a.stb(RCX, 0, RAX);
                }
                Ok(Type::Unit)
            }
            "__buf" => {
                // رشته‌ی n بایتی صفر برای استفاده به‌عنوان بافر خام
                self.expr(&args[0], Some(&Type::Int))?;
                self.a.push_rax();
                self.a.mov(RDI, RAX);
                let l = self.rt.sb_new;
                self.a.call(l);
                self.a.pop(RCX);
                self.a.st(RAX, 0, RCX);
                self.a.st(RAX, 8, RCX);
                Ok(Type::Str)
            }
            "__str_at" => {
                // (نشانی، تعداد بایت) -> رشته‌ی تازه
                self.expr(&args[0], Some(&Type::Int))?;
                self.a.push_rax();
                self.expr(&args[1], Some(&Type::Int))?;
                self.a.mov(RSI, RAX);
                self.a.pop(RDI);
                let l = self.rt.str_from;
                self.a.call(l);
                Ok(Type::Str)
            }
            "__argv" => {
                // نشانی [argc][argv...][0][envp...][0]
                self.a.mov_data(RAX, self.argv_slot);
                self.a.ld(RAX, RAX, 0);
                Ok(Type::Int)
            }
            "__os_errors" => {
                let mut t = String::new();
                for n in 0..134 {
                    t.push_str(&std::io::Error::from_raw_os_error(n).to_string());
                    t.push('\n');
                }
                let o = self.intern(&t);
                self.a.mov_data(RAX, o);
                Ok(Type::Str)
            }
            "__fbits" => {
                self.expr(&args[0], None)?;
                Ok(Type::Int)
            }
            "__bitsf" => {
                self.expr(&args[0], None)?;
                Ok(Type::Float)
            }
            "__f2i_raw" => {
                self.expr(&args[0], None)?;
                self.a.movq_xr(0, RAX);
                self.a.cvttsd2si(RAX, 0);
                Ok(Type::Int)
            }
            "__tr" => {
                let Expr::Str(s) = &args[0] else { return internal("نوع‌های ناسازگار (خطای داخلی)") };
                let t = crate::i18n::tr(s);
                let o = self.intern(&t);
                self.a.mov_data(RAX, o);
                Ok(Type::Str)
            }
            "__write_err" => {
                self.expr(&args[0], None)?;
                let l = self.rt.write_err;
                self.a.call(l);
                Ok(Type::Unit)
            }
            "__exit" => {
                self.expr(&args[0], None)?;
                self.a.mov(RDI, RAX);
                let l = self.rt.exit;
                self.a.jmp(l);
                Ok(Type::Unit)
            }
            "__tab" | "__tablen" => {
                let Expr::Str(tn) = &args[0] else { return internal("نوع‌های ناسازگار (خطای داخلی)") };
                let (off, n) = self.table(tn)?;
                if name == "__tablen" {
                    self.a.movi(RAX, n as i64);
                } else {
                    self.expr(&args[1], Some(&Type::Int))?;
                    self.a.mov_data(RCX, off);
                    self.a.ldx(RAX, RCX, RAX, 0);
                }
                Ok(Type::Int)
            }
            "__map_key_at" | "__map_val_at" => {
                let t = self.expr(&args[0], None)?;
                self.a.mov(RDI, RAX);
                let f = self.rt.map_flush;
                self.a.call(f);
                self.a.push_rax();
                self.expr(&args[1], Some(&Type::Int))?;
                self.a.ld(RCX, RSP, 0);
                self.a.ld(RCX, RCX, 32);
                self.a.add(RAX, RAX);
                let off = if name == "__map_key_at" { 0 } else { 8 };
                self.a.ldx(RAX, RCX, RAX, off);
                let rt = match &t {
                    Type::Map(k, v) => if name == "__map_key_at" { (**k).clone() } else { (**v).clone() },
                    _ => return internal("نوع‌های ناسازگار (خطای داخلی)"),
                };
                self.bump(&rt);
                self.drop_under(&t);
                Ok(rt)
            }
            "__map_has" => {
                let t = self.expr(&args[0], None)?;
                self.a.push_rax();
                self.expr(&args[1], None)?;
                self.a.mov(RSI, RAX);
                self.a.ld(RDI, RSP, 0);
                let l = self.rt.map_find;
                self.a.call(l);
                self.a.mov(RAX, RDX);
                self.drop_under(&t);
                Ok(Type::Bool)
            }
            "__new_list" => {
                let et = match want {
                    Some(Type::Array(t)) => (**t).clone(),
                    _ => unknown(),
                };
                self.expr(&args[0], Some(&Type::Int))?;
                self.a.mov(RDI, RAX);
                self.a.movi(RSI, is_obj(&et) as i64);
                let l = self.rt.seq_new;
                self.a.call(l);
                Ok(Type::Array(Box::new(et)))
            }
            _ if crate::builtins::find(name).is_some() => unsup(&format!("تابع داخلی «{}» (فعلاً فقط در مفسر)", name)),
            _ => unsup(FNVAL),
        }
    }

    /// تابع نام‌دار به‌عنوان مقدار: شیء بستار با تابع واسط
    fn fn_value(&mut self, name: &str) -> R<Type> {
        let f = self.funcs[name].clone();
        if !f.type_params.is_empty() {
            return unsup(FNVAL);
        }
        let inst = self.instance(name, &HashMap::new())?;
        let n = inst.params.len();
        let ad = match self.adapters.get(name) {
            Some(&l) => l,
            None => {
                let over = self.a.new_label();
                let l = self.a.new_label();
                self.a.jmp(over);
                self.a.bind(l);
                self.a.push_rbp();
                self.a.mov_rbp_rsp();
                for i in 0..n {
                    self.a.ld(RAX, RBP, 24 + 8 * (n - 1 - i) as i32);
                    self.a.push_rax();
                }
                self.a.call(inst.label);
                self.a.push_rax();
                self.a.ld(RDI, RBP, 16);
                self.call_drop();
                self.a.pop_rax();
                self.a.mov_rsp_rbp();
                self.a.pop_rbp();
                self.a.ret();
                self.a.bind(over);
                self.adapters.insert(name.to_string(), l);
                l
            }
        };
        // بستار: [fn][نمایش «<fn نام>»]؛ بیت ۶۲ سرآیند = تابع نام‌دار (برابری با نام، مثل مفسر)
        self.a.movi(RDI, 2);
        self.a.movi(RSI, 1 << 62);
        let on = self.rt.obj_new;
        self.a.call(on);
        self.a.lea_label(RCX, ad);
        self.a.st(RAX, 24, RCX);
        let d = self.intern(&format!("<fn {}>", name));
        self.a.mov_data(RCX, d);
        self.a.st(RAX, 32, RCX);
        Ok(Type::Func(inst.params, Box::new(inst.ret)))
    }

    /// نام‌هایی که بدنه‌ی تابع بی‌نام به کار می‌برد
    fn names_in(e: &Expr, out: &mut Vec<String>) {
        let mut go = |x: &Expr| Self::names_in(x, out);
        match e {
            Expr::Var(n, _) => out.push(n.clone()),
            Expr::Unary(_, x, _) | Expr::Try(x, _) | Expr::Field(x, _, _) => go(x),
            Expr::Binary(_, a, b, _) | Expr::Index(a, b, _) => {
                go(a);
                go(b);
            }
            Expr::Call(n, xs, _) => {
                out.push(n.clone());
                for x in xs {
                    Self::names_in(x, out);
                }
            }
            Expr::CallNamed(n, xs, _) => {
                out.push(n.clone());
                for (_, x) in xs {
                    Self::names_in(x, out);
                }
            }
            Expr::Array(xs, _) => {
                for x in xs {
                    go(x);
                }
            }
            Expr::MapLit(ps, _) => {
                for (a, b) in ps {
                    Self::names_in(a, out);
                    Self::names_in(b, out);
                }
            }
            Expr::Method(r, _, xs, _) => {
                Self::names_in(r, out);
                for (_, x) in xs {
                    Self::names_in(x, out);
                }
            }
            Expr::Lambda(_, b, _) => go(b),
            _ => {}
        }
    }

    fn lambda(&mut self, params: &[(String, Option<Type>)], body: &Expr, want: Option<&Type>) -> R<Type> {
        let wps = match want {
            Some(Type::Func(ps, _)) => ps.clone(),
            _ => vec![],
        };
        let mut pts = Vec::new();
        for (i, (_, t)) in params.iter().enumerate() {
            let t = match t {
                Some(t) => self.res(t),
                None => wps.get(i).cloned().unwrap_or_else(unknown),
            };
            if is_unknown(&t) {
                return unsup(FNVAL);
            }
            pts.push(t);
        }
        // متغیرهای گرفته‌شده (کپی مقدار هنگام ساخت، مثل مفسر)
        let mut names = Vec::new();
        Self::names_in(body, &mut names);
        let mut caps: Vec<(String, i32, Type)> = Vec::new();
        for n in names {
            if params.iter().any(|p| p.0 == n) || caps.iter().any(|c| c.0 == n) {
                continue;
            }
            if let Some((off, t)) = self.lookup(&n) {
                caps.push((n, off, t));
            }
        }
        // بدنه همین‌جا کامپایل می‌شود (با پرش از رویش) تا نوع خروجی معلوم شود
        let over = self.a.new_label();
        let fl = self.a.new_label();
        self.a.jmp(over);
        self.a.bind(fl);
        let outer = std::mem::replace(&mut self.f, Frame::new());
        let outer_line = self.line;
        self.a.push_rbp();
        self.a.mov_rbp_rsp();
        let pos = self.a.sub_rsp_imm32(0);
        self.zero_frame();
        let n = params.len();
        let mut pslots = Vec::new();
        for (i, (p, t)) in params.iter().zip(&pts).enumerate() {
            let off = 24 + 8 * (n - 1 - i) as i32;
            self.declare(&p.0, off, t.clone());
            pslots.push((off, t.clone()));
        }
        // بستار خودش (آرگومان پنهان) هم ارجاعی است که این تابع رها می‌کند
        pslots.push((16, Type::Func(vec![], Box::new(Type::Unit))));
        for (j, (cn, _, ct)) in caps.iter().enumerate() {
            self.a.ld(RAX, RBP, 16);
            self.a.ld(RAX, RAX, 40 + 8 * j as i32);
            self.bump(ct);
            let off = self.alloc_slot();
            self.a.store_rbp_rax(off);
            self.own(off, ct);
            self.declare(cn, off, ct.clone());
        }
        self.f.epilogue = self.a.new_label();
        let want_ret = match want {
            Some(Type::Func(_, r)) if !is_unknown(r) => Some((**r).clone()),
            _ => None,
        };
        self.f.ret = want_ret.clone().unwrap_or_else(unknown);
        let pnames: Vec<String> = params.iter().map(|p| p.0.clone()).collect();
        let outer_moves = std::mem::replace(&mut self.moves, moves::of_lambda(&pnames, body));
        let r = self.value(body, want_ret.as_ref());
        self.moves = outer_moves;
        let ep = self.f.epilogue;
        self.a.bind(ep);
        self.drop_frame(&pslots);
        self.a.mov_rsp_rbp();
        self.a.pop_rbp();
        self.a.ret();
        self.patch_frame(pos);
        self.f = outer;
        self.line = outer_line;
        let rt = r?;
        self.a.bind(over);
        // شیء بستار: [fn][گرفته‌ها...]
        for (_, off, ct) in &caps {
            self.a.load_rax_rbp(*off);
            self.bump(ct);
            self.a.push_rax();
        }
        let types: Vec<Type> = caps.iter().map(|c| c.2.clone()).collect();
        let mut all = vec![Type::Int, Type::Int];
        all.extend(types);
        // fn در کلمه‌ی اول، نمایش «<fn (پارامترها)>» در دومی، گرفته‌ها (push‌شده) از سومی
        let n_caps = caps.len();
        self.a.movi(RDI, (n_caps + 2) as i64);
        self.a.movi(RSI, Self::mask_of(&all, 0));
        let on = self.rt.obj_new;
        self.a.call(on);
        self.a.lea_label(RCX, fl);
        self.a.st(RAX, 24, RCX);
        let names: Vec<String> = params.iter().map(|p| p.0.clone()).collect();
        let d = self.intern(&format!("<fn ({})>", names.join(", ")));
        self.a.mov_data(RCX, d);
        self.a.st(RAX, 32, RCX);
        for j in (0..n_caps).rev() {
            self.a.pop(RCX);
            self.a.st(RAX, 40 + 8 * j as i32, RCX);
        }
        Ok(Type::Func(pts, Box::new(rt)))
    }

    // ---------------- متدها ----------------

    fn method(&mut self, recv: &Expr, m: &str, args: &[(Option<String>, Expr)], want: Option<&Type>) -> R<Type> {
        let n0 = self.clone_marks.len();
        let r = self.method_in(recv, m, args, want);
        self.unmark_to(n0);
        r
    }

    fn method_in(&mut self, recv: &Expr, m: &str, args: &[(Option<String>, Expr)], want: Option<&Type>) -> R<Type> {
        let plain: Vec<Expr> = self.clone_args(args);
        // Shape.Circle(r: 2.0)
        if let Expr::Var(n, _) = recv {
            if self.enums.contains_key(n) && !self.is_local_or_global(n) {
                return self.construct_variant(&Type::Named(n.clone()), m, args);
            }
        }
        // متدهای تغییردهنده روی مکان
        if Self::is_place(recv) {
            if let Some(rt) = self.peek_type(recv) {
                let mutating = match &rt {
                    Type::Array(_) => matches!(m, "push" | "pop" | "insert" | "remove_at" | "clear"),
                    Type::Map(..) => matches!(m, "remove" | "clear"),
                    _ => false,
                };
                let impl_name = format!("{}.{}", type_key(&rt), m);
                if mutating && !self.funcs.contains_key(&impl_name) {
                    let t = self.place(recv, false)?;
                    self.make_unique(&t);
                    return self.mutate(&t, m, &plain);
                }
            }
        }
        let t = self.expr(recv, None)?;
        self.a.push_rax();
        let impl_name = format!("{}.{}", type_key(&t), m);
        if self.funcs.contains_key(&impl_name) {
            let f = self.funcs[&impl_name].clone();
            let names: Vec<String> = f.params.iter().skip(1).map(|p| p.name.clone()).collect();
            let ex: Vec<Expr> = if args.iter().any(|a| a.0.is_some()) {
                let refs = Self::order(&names, args)?;
                self.clone_refs(refs)
            } else {
                plain
            };
            return self.call_fn(&impl_name, &[t], &ex, want);
        }
        let pre = match &t {
            Type::Array(_) => Some("__list_"),
            Type::Map(..) => Some("__map_"),
            Type::Option(_) => Some("__opt_"),
            Type::Result(..) => Some("__res_"),
            _ => None,
        };
        if let Some(p) = pre {
            if m == "len" {
                self.a.ld(RDI, RSP, 0);
                let f = self.rt.map_flush_any;
                self.a.call(f);
                self.a.ld(RAX, RAX, 16);
                self.drop_under(&t);
                return Ok(Type::Int);
            }
            let name = format!("{}{}", p, m);
            if self.funcs.contains_key(&name) {
                return self.call_fn(&name, &[t], &plain, want);
            }
            if m == "has" {
                self.a.pop_rax();
                self.a.push_rax();
                self.expr(&plain[0], None)?;
                self.a.mov(RSI, RAX);
                self.a.ld(RDI, RSP, 0);
                let l = self.rt.map_find;
                self.a.call(l);
                self.a.mov(RAX, RDX);
                self.drop_under(&t);
                return Ok(Type::Bool);
            }
        }
        // فراخوانی یکسان: x.f(a) = f(x, a)
        if self.funcs.contains_key(m) {
            let f = self.funcs[m].clone();
            let names: Vec<String> = f.params.iter().skip(1).map(|p| p.name.clone()).collect();
            let ex: Vec<Expr> = if args.iter().any(|a| a.0.is_some()) {
                let refs = Self::order(&names, args)?;
                self.clone_refs(refs)
            } else {
                plain
            };
            return self.call_fn(m, &[t], &ex, want);
        }
        if crate::builtins::find(m).is_some() {
            return unsup(&format!("تابع داخلی «{}» (فعلاً فقط در مفسر)", m));
        }
        internal("نوع‌های ناسازگار (خطای داخلی)")
    }

    /// rax = شیء یکتای فهرست/Map
    fn mutate(&mut self, t: &Type, m: &str, args: &[Expr]) -> R<Type> {
        match (t, m) {
            (Type::Array(et), "push") => {
                let et = (**et).clone();
                self.a.push_rax();
                let vt = self.value(&args[0], Some(&et))?;
                self.a.mov(RSI, RAX);
                self.a.pop(RDI);
                if is_obj(&vt) {
                    self.a.movi(RCX, 1 | i64::MIN);
                    self.a.st(RDI, 8, RCX);
                }
                self.a.push(RSI);
                let l = self.rt.seq_reserve;
                self.a.call(l);
                self.a.pop(RSI);
                // rax = فهرست
                self.a.ld(RCX, RAX, 16);
                self.a.ld(RDX, RAX, 32);
                self.a.stx(RDX, RCX, 0, RSI);
                self.a.addi(RCX, 1);
                self.a.st(RAX, 16, RCX);
                Ok(Type::Unit)
            }
            (Type::Array(et), "pop") => {
                let ok = self.a.new_label();
                self.a.ld(RCX, RAX, 16);
                self.a.test(RCX, RCX);
                self.a.jcc(JNE, ok);
                self.call_pushed("__pop_fail", &[])?;
                self.a.bind(ok);
                self.a.subi(RCX, 1);
                self.a.st(RAX, 16, RCX);
                self.a.ld(RDX, RAX, 32);
                self.a.ldx(RAX, RDX, RCX, 0);
                Ok((**et).clone())
            }
            (Type::Array(et), "insert") => {
                let et = (**et).clone();
                self.a.push_rax();
                self.expr(&args[0], Some(&Type::Int))?;
                self.a.push_rax();
                let vt = self.value(&args[1], Some(&et))?;
                self.a.push_rax();
                self.a.ld(RDI, RSP, 16);
                self.a.ld(RSI, RSP, 8);
                self.index_check(RDI, RSI, true)?;
                if is_obj(&vt) {
                    self.a.movi(RCX, 1 | i64::MIN);
                    self.a.st(RDI, 8, RCX);
                }
                let l = self.rt.seq_insert;
                self.a.call(l);
                self.a.pop(RCX);
                self.a.st(RAX, 0, RCX);
                self.a.add_rsp_imm32(16);
                Ok(Type::Unit)
            }
            (Type::Array(et), "remove_at") => {
                self.a.push_rax();
                self.expr(&args[0], Some(&Type::Int))?;
                self.a.mov(RSI, RAX);
                self.a.ld(RDI, RSP, 0);
                self.index_check(RDI, RSI, false)?;
                self.a.ld(RDX, RDI, 32);
                self.a.ldx(RAX, RDX, RSI, 0);
                self.a.push_rax();
                let l = self.rt.seq_remove;
                self.a.call(l);
                self.a.pop_rax();
                self.a.add_rsp_imm32(8);
                Ok((**et).clone())
            }
            (Type::Array(_) | Type::Map(..), "clear") => {
                self.a.xor(RCX, RCX);
                self.a.st(RAX, 16, RCX);
                self.a.st(RAX, 40, RCX);
                Ok(Type::Unit)
            }
            (Type::Map(k, _), "remove") => {
                let k = (**k).clone();
                self.a.push_rax();
                self.expr(&args[0], Some(&k))?;
                self.a.mov(RSI, RAX);
                self.a.ld(RDI, RSP, 0);
                let l = self.rt.map_find;
                self.a.call(l);
                let skip = self.a.new_label();
                self.a.test(RDX, RDX);
                self.a.jcc(JE, skip);
                self.a.mov(RSI, RAX);
                self.a.ld(RDI, RSP, 0);
                let l = self.rt.seq_remove;
                self.a.call(l);
                self.a.bind(skip);
                self.a.add_rsp_imm32(8);
                Ok(Type::Unit)
            }
            _ => internal("نوع‌های ناسازگار (خطای داخلی)"),
        }
    }
}
