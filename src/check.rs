// زبان ققنوس — مجوز ققنوس (LICENSE). بررسی نوع: نوع‌های پایه، فهرست، Map، struct، enum، match (فاز ۰۳).
// پیام‌ها فارسی‌اند و هنگام چاپ به زبان کاربر ترجمه می‌شوند (i18n/compiler، D-044).

use crate::ast::*;
use std::collections::HashMap;

#[derive(Clone)]
struct Sig {
    params: Vec<Type>,
    names: Vec<String>,
    ret: Type,
    /// پارامترهای نوع و محدودیت‌هایشان (برای تابع generic)
    tparams: Vec<(String, Vec<String>)>,
}

type Subst = HashMap<String, Type>;

/// یکسان‌سازی نوع الگو (با Param) با نوع واقعی؛ پارامترهای پیدا شده در m
fn unify(p: &Type, a: &Type, m: &mut Subst) -> bool {
    match (p, a) {
        (Type::Param(n), _) => match m.get(n) {
            Some(b) => b == a,
            None => {
                m.insert(n.clone(), a.clone());
                true
            }
        },
        (Type::Array(x), Type::Array(y)) | (Type::Option(x), Type::Option(y)) => unify(x, y, m),
        (Type::Map(k1, v1), Type::Map(k2, v2)) | (Type::Result(k1, v1), Type::Result(k2, v2)) => {
            unify(k1, k2, m) && unify(v1, v2, m)
        }
        (Type::Func(ps, r), Type::Func(qs, s)) => {
            ps.len() == qs.len() && ps.iter().zip(qs).all(|(x, y)| unify(x, y, m)) && unify(r, s, m)
        }
        (Type::App(n1, xs), Type::App(n2, ys)) => n1 == n2 && xs.len() == ys.len() && xs.iter().zip(ys).all(|(x, y)| unify(x, y, m)),
        _ => p == a,
    }
}

fn subst(t: &Type, m: &Subst) -> Type {
    match t {
        Type::Param(n) => m.get(n).cloned().unwrap_or_else(|| t.clone()),
        Type::Array(x) => Type::Array(Box::new(subst(x, m))),
        Type::Option(x) => Type::Option(Box::new(subst(x, m))),
        Type::Map(k, v) => Type::Map(Box::new(subst(k, m)), Box::new(subst(v, m))),
        Type::Result(k, v) => Type::Result(Box::new(subst(k, m)), Box::new(subst(v, m))),
        Type::Func(ps, r) => Type::Func(ps.iter().map(|p| subst(p, m)).collect(), Box::new(subst(r, m))),
        Type::App(n, xs) => Type::App(n.clone(), xs.iter().map(|x| subst(x, m)).collect()),
        other => other.clone(),
    }
}

fn has_param(t: &Type) -> bool {
    match t {
        Type::Param(_) => true,
        Type::Array(x) | Type::Option(x) => has_param(x),
        Type::Map(k, v) | Type::Result(k, v) => has_param(k) || has_param(v),
        Type::Func(ps, r) => ps.iter().any(has_param) || has_param(r),
        Type::App(_, xs) => xs.iter().any(has_param),
        _ => false,
    }
}

#[derive(Clone)]
struct VarInfo {
    ty: Type,
    mutable: bool,
}

/// امضای متدهای داخلی فهرست و Map: (پارامترها، خروجی، تغییردهنده)
type MethodSig = (Vec<Type>, Type, bool);

struct Checker {
    funcs: HashMap<String, Sig>,
    structs: HashMap<String, Vec<(String, Type)>>,
    struct_tparams: HashMap<String, Vec<String>>,
    traits: HashMap<String, Vec<(String, Vec<Type>, Type)>>,
    /// (کلید نوع، رابط) هایی که impl شده‌اند
    impls: Vec<(String, String)>,
    /// پارامترهای نوع تابع generic جاری
    tparams: HashMap<String, Vec<String>>,
    enums: HashMap<String, Vec<(String, Vec<(String, Type)>)>>,
    globals: HashMap<String, VarInfo>,
    scopes: Vec<HashMap<String, VarInfo>>,
    ret: Option<Type>,
    loops: usize,
}

fn err<T>(line: usize, msg: String) -> Result<T, String> {
    Err(format!("خطا [خط {}]: {}", line, msg))
}

pub fn is_builtin(name: &str) -> bool {
    matches!(name, "print" | "len" | "str" | "int" | "float" | "Some" | "None" | "Ok" | "Err")
        || crate::builtins::find(name).is_some()
}

fn stmt_returns(s: &Stmt) -> bool {
    match s {
        Stmt::Return(_, _) => true,
        Stmt::If { branches, else_body, .. } => match else_body {
            Some(eb) => branches.iter().all(|(_, b)| always_returns(b)) && always_returns(eb),
            None => false,
        },
        // match پذیرفته‌شده همیشه کامل است؛ پس اگر همه‌ی شاخه‌ها برگردانند، match برمی‌گرداند
        Stmt::Match { arms, .. } => !arms.is_empty() && arms.iter().all(|a| always_returns(&a.body)),
        _ => false,
    }
}

fn always_returns(stmts: &[Stmt]) -> bool {
    stmts.iter().any(stmt_returns)
}

pub fn check_program(p: &Program) -> Result<(), String> {
    let mut c = Checker {
        funcs: HashMap::new(),
        structs: HashMap::new(),
        struct_tparams: HashMap::new(),
        traits: HashMap::new(),
        impls: Vec::new(),
        tparams: HashMap::new(),
        enums: HashMap::new(),
        globals: HashMap::new(),
        scopes: vec![HashMap::new()],
        ret: None,
        loops: 0,
    };
    // ۱. نام نوع‌ها
    for s in &p.structs {
        if Type::from_name(&s.name).is_some() || c.structs.contains_key(&s.name) || s.name == "Map" {
            return err(s.line, format!("نوع «{}» دوباره تعریف شده است", s.name));
        }
        c.structs.insert(s.name.clone(), s.fields.clone());
        c.struct_tparams.insert(s.name.clone(), s.type_params.clone());
    }
    for t in &p.traits {
        if c.traits.contains_key(&t.name) {
            return err(t.line, format!("نوع «{}» دوباره تعریف شده است", t.name));
        }
        c.traits.insert(t.name.clone(), t.methods.clone());
    }
    for e in &p.enums {
        if Type::from_name(&e.name).is_some() || c.structs.contains_key(&e.name) || c.enums.contains_key(&e.name) {
            return err(e.line, format!("نوع «{}» دوباره تعریف شده است", e.name));
        }
        c.enums.insert(e.name.clone(), e.variants.clone());
    }
    // ۲. درستی نوع فیلدها و حالت‌ها
    for s in &p.structs {
        c.tparams = s.type_params.iter().map(|n| (n.clone(), Vec::new())).collect();
        let mut seen = Vec::new();
        for (f, t) in &s.fields {
            if seen.contains(f) {
                return err(s.line, format!("فیلد «{}» تکراری است", f));
            }
            seen.push(f.clone());
            c.valid_type(t, s.line)?;
        }
    }
    c.tparams.clear();
    for e in &p.enums {
        let mut seen = Vec::new();
        for (v, fields) in &e.variants {
            if seen.contains(v) {
                return err(e.line, format!("حالت «{}» تکراری است", v));
            }
            seen.push(v.clone());
            for (_, t) in fields {
                c.valid_type(t, e.line)?;
            }
        }
    }
    // ۳. امضای توابع
    for f in &p.funcs {
        if is_builtin(&f.name) {
            return err(f.line, format!("نام «{}» برای تابع داخلی رزرو شده است", f.name));
        }
        if c.funcs.contains_key(&f.name) || c.structs.contains_key(&f.name) {
            return err(f.line, format!("تابع «{}» دوباره تعریف شده است", f.name));
        }
        c.tparams = f.type_params.iter().cloned().collect();
        for (_, bounds) in &f.type_params {
            for b in bounds {
                if !c.traits.contains_key(b) {
                    return err(f.line, format!("رابط «{}» تعریف نشده است", b));
                }
            }
        }
        for q in &f.params {
            c.valid_type(&q.ty, f.line)?;
        }
        c.valid_type(&f.ret, f.line)?;
        c.funcs.insert(
            f.name.clone(),
            Sig {
                params: f.params.iter().map(|q| q.ty.clone()).collect(),
                names: f.params.iter().map(|q| q.name.clone()).collect(),
                ret: f.ret.clone(),
                tparams: f.type_params.clone(),
            },
        );
    }
    c.tparams.clear();
    // impl ها: رابط موجود و همه‌ی متدها با امضای درست
    for im in &p.impls {
        c.valid_type(&im.target, im.line)?;
        let key = type_key(&im.target);
        if let Some(tn) = &im.trait_name {
            let methods = match c.traits.get(tn) {
                Some(m) => m.clone(),
                None => return err(im.line, format!("رابط «{}» تعریف نشده است", tn)),
            };
            let mut self_m = Subst::new();
            self_m.insert("Self".into(), im.target.clone());
            for (mname, params, ret) in &methods {
                let fname = format!("{}.{}", key, mname);
                let Some(sig) = c.funcs.get(&fname) else {
                    return err(im.line, format!("پیاده‌سازی «{}» برای {} متد «{}» را ندارد", tn, im.target.name(), mname));
                };
                let want: Vec<Type> = params.iter().map(|t| subst(t, &self_m)).collect();
                if sig.params.get(1..).map(|p| p.to_vec()) != Some(want) || sig.ret != subst(ret, &self_m) {
                    return err(im.line, format!("متد «{}» در پیاده‌سازی «{}» با امضای رابط نمی‌خواند", mname, tn));
                }
            }
            c.impls.push((key, tn.clone()));
        }
    }
    // ۴. متغیرهای سراسری به ترتیب
    for g in &p.globals {
        c.scopes = vec![HashMap::new()];
        if let Some(a) = &g.ty {
            c.valid_type(a, g.line)?;
        }
        let t = c.check_expr_expect(&g.value, g.ty.as_ref())?;
        if t == Type::Unit {
            return err(g.line, "مقدار Unit را نمی‌توان در متغیر گذاشت".to_string());
        }
        if let Some(a) = &g.ty {
            if *a != t {
                return err(g.line, format!("نوع اعلام‌شده {} با نوع مقدار {} نمی‌خواند", a.name(), t.name()));
            }
        }
        if c.globals.contains_key(&g.name) {
            return err(g.line, format!("متغیر سراسری «{}» دوباره تعریف شده است", g.name));
        }
        c.globals.insert(g.name.clone(), VarInfo { ty: t, mutable: true });
    }
    for f in &p.funcs {
        c.check_func(f)?;
    }
    c.scopes = vec![HashMap::new()];
    c.ret = None;
    c.loops = 0;
    c.check_stmts(&p.main)
}

impl Checker {
    fn valid_type(&self, t: &Type, line: usize) -> Result<(), String> {
        match t {
            Type::Param(n) => {
                if self.tparams.contains_key(n) || n == "Self" {
                    Ok(())
                } else {
                    err(line, format!("نوع «{}» وجود ندارد (Int, Float, Bool, Str, Unit)", n))
                }
            }
            Type::App(n, args) => {
                let want = self.struct_tparams.get(n).map(|v| v.len()).unwrap_or(0);
                if !self.structs.contains_key(n) {
                    return err(line, format!("نوع «{}» وجود ندارد (Int, Float, Bool, Str, Unit)", n));
                }
                if want != args.len() {
                    return err(line, format!("نوع «{}»: تعداد پارامترهای نوع لازم {}، داده‌شده {}", n, want, args.len()));
                }
                for a in args {
                    self.valid_type(a, line)?;
                }
                Ok(())
            }
            Type::Array(inner) => self.valid_type(inner, line),
            Type::Map(k, v) => {
                if !matches!(**k, Type::Int | Type::Str | Type::Bool) {
                    return err(line, format!("کلید Map باید Int، Str یا Bool باشد، نه {}", k.name()));
                }
                self.valid_type(v, line)
            }
            Type::Option(t) => self.valid_type(t, line),
            Type::Result(t, e) => {
                self.valid_type(t, line)?;
                self.valid_type(e, line)
            }
            Type::Func(ps, r) => {
                for p in ps {
                    self.valid_type(p, line)?;
                }
                self.valid_type(r, line)
            }
            Type::Named(n) => {
                let need = self.struct_tparams.get(n).map(|v| v.len()).unwrap_or(0);
                if need > 0 {
                    return err(line, format!("نوع «{}»: تعداد پارامترهای نوع لازم {}، داده‌شده {}", n, need, 0));
                }
                if self.structs.contains_key(n) || self.enums.contains_key(n) {
                    Ok(())
                } else {
                    err(line, format!("نوع «{}» وجود ندارد (Int, Float, Bool, Str, Unit)", n))
                }
            }
            _ => Ok(()),
        }
    }

    fn check_func(&mut self, f: &Func) -> Result<(), String> {
        self.tparams = f.type_params.iter().cloned().collect();
        let r = self.check_func_body(f);
        self.tparams.clear();
        r
    }

    /// آیا نوع t رابط tr را پیاده کرده است؟ (برای T از محدودیت‌های T)
    fn implements(&self, t: &Type, tr: &str) -> bool {
        match t {
            Type::Param(n) => self.tparams.get(n).map(|b| b.iter().any(|x| x == tr)).unwrap_or(false),
            other => {
                let k = type_key(other);
                self.impls.iter().any(|(a, b)| *a == k && b == tr)
            }
        }
    }

    /// فراخوانی generic: نوع پارامترها از آرگومان‌ها حدس زده و محدودیت‌ها بررسی می‌شوند
    #[allow(clippy::too_many_arguments)]
    fn check_generic(
        &mut self,
        what: &str,
        params: &[Type],
        names: &[String],
        tparams: &[(String, Vec<String>)],
        ret: &Type,
        pre: &[Type],
        args: &[(Option<String>, Expr)],
        seed: Subst,
        line: usize,
    ) -> Result<Type, String> {
        if pre.len() + args.len() != params.len() {
            return err(line, format!("تابع «{}» {} آرگومان می‌خواهد ولی {} داده شد", what, params.len(), pre.len() + args.len()));
        }
        let mut m = seed;
        for (i, t) in pre.iter().enumerate() {
            if !unify(&params[i], t, &mut m) {
                return err(line, format!("آرگومان {} تابع «{}» باید {} باشد ولی {} است", i + 1, what, params[i].name(), t.name()));
            }
        }
        // جای هر آرگومان (با نام یا به ترتیب)
        let mut slots: Vec<(usize, &Expr)> = Vec::new();
        for (pos, (n, e)) in args.iter().enumerate() {
            let idx = match n {
                Some(n) => match names.iter().position(|x| x == n) {
                    Some(i) => i,
                    None => return err(line, format!("ساختار «{}» فیلدی به نام «{}» ندارد", what, n)),
                },
                None => pre.len() + pos,
            };
            if slots.iter().any(|(i, _)| *i == idx) {
                return err(line, format!("آرگومان «{}» تکراری است", names.get(idx).cloned().unwrap_or_default()));
            }
            slots.push((idx, e));
        }
        // اول آرگومان‌های عادی، بعد تابع‌های بی‌نام (تا نوع پارامترشان معلوم باشد)
        for lambdas in [false, true] {
            for (idx, e) in &slots {
                if matches!(e, Expr::Lambda(..)) != lambdas {
                    continue;
                }
                let want = subst(&params[*idx], &m);
                let t = self.check_expr_expect(e, Some(&want))?;
                if !unify(&params[*idx], &t, &mut m) {
                    return err(line, format!("آرگومان {} تابع «{}» باید {} باشد ولی {} است", idx + 1, what, want.name(), t.name()));
                }
            }
        }
        for (tp, bounds) in tparams {
            let Some(t) = m.get(tp).cloned() else {
                return err(line, format!("نوع پارامتر «{}» از آرگومان‌ها معلوم نمی‌شود", tp));
            };
            for b in bounds {
                if !self.implements(&t, b) {
                    return err(line, format!("نوع {} رابط «{}» را پیاده نکرده است", t.name(), b));
                }
            }
        }
        let r = subst(ret, &m);
        if has_param(&r) && tparams.iter().any(|(n, _)| !m.contains_key(n)) {
            return err(line, format!("نوع پارامتر «{}» از آرگومان‌ها معلوم نمی‌شود", tparams[0].0));
        }
        Ok(r)
    }

    /// ساختن struct (generic یا نه)
    fn construct(&mut self, name: &str, args: &[(Option<String>, Expr)], expect: Option<&Type>, line: usize) -> Result<Type, String> {
        let fields = self.structs[name].clone();
        let tps = self.struct_tparams.get(name).cloned().unwrap_or_default();
        let types: Vec<Type> = fields.iter().map(|(_, t)| t.clone()).collect();
        let names: Vec<String> = fields.iter().map(|(n, _)| n.clone()).collect();
        if tps.is_empty() {
            self.check_args(name, &types, &names, args, line)?;
            return Ok(Type::Named(name.to_string()));
        }
        let mut seed = Subst::new();
        if let Some(Type::App(n, xs)) = expect {
            if n == name && xs.len() == tps.len() {
                for (p, x) in tps.iter().zip(xs) {
                    seed.insert(p.clone(), x.clone());
                }
            }
        }
        let ret = Type::App(name.to_string(), tps.iter().map(|p| Type::Param(p.clone())).collect());
        let tparams: Vec<(String, Vec<String>)> = tps.iter().map(|p| (p.clone(), Vec::new())).collect();
        self.check_generic(name, &types, &names, &tparams, &ret, &[], args, seed, line)
    }

    fn check_func_body(&mut self, f: &Func) -> Result<(), String> {
        self.scopes = vec![HashMap::new()];
        for q in &f.params {
            if self.scopes[0].contains_key(&q.name) {
                return err(f.line, format!("پارامتر «{}» تکراری است", q.name));
            }
            self.scopes[0].insert(q.name.clone(), VarInfo { ty: q.ty.clone(), mutable: false });
        }
        self.ret = Some(f.ret.clone());
        self.loops = 0;
        self.check_stmts(&f.body)?;
        if f.ret != Type::Unit && !always_returns(&f.body) {
            return err(f.line, format!("تابع «{}» باید در همه‌ی مسیرها مقدار {} برگرداند", f.name, f.ret.name()));
        }
        Ok(())
    }

    fn lookup(&self, name: &str) -> Option<&VarInfo> {
        self.scopes.iter().rev().find_map(|s| s.get(name)).or_else(|| self.globals.get(name))
    }

    fn check_block(&mut self, stmts: &[Stmt]) -> Result<(), String> {
        self.scopes.push(HashMap::new());
        let r = self.check_stmts(stmts);
        self.scopes.pop();
        r
    }

    fn check_stmts(&mut self, stmts: &[Stmt]) -> Result<(), String> {
        for s in stmts {
            self.check_stmt(s)?;
        }
        Ok(())
    }

    fn declare(&mut self, name: &str, ty: Type, mutable: bool, line: usize) -> Result<(), String> {
        let scope = self.scopes.last_mut().unwrap();
        if scope.contains_key(name) {
            return err(line, format!("متغیر «{}» در همین محدوده قبلاً تعریف شده است", name));
        }
        scope.insert(name.to_string(), VarInfo { ty, mutable });
        Ok(())
    }

    /// ریشه‌ی یک مقصد قابل تغییر (`p.x[2].y` -> «p»)
    fn place_root(e: &Expr) -> Option<&str> {
        match e {
            Expr::Var(n, _) => Some(n),
            Expr::Field(b, _, _) | Expr::Index(b, _, _) => Self::place_root(b),
            _ => None,
        }
    }

    fn require_mutable_place(&self, e: &Expr, what: &str, line: usize) -> Result<(), String> {
        let ok = match Self::place_root(e) {
            Some(n) => self.lookup(n).map(|v| v.mutable).unwrap_or(false),
            None => false,
        };
        if ok {
            Ok(())
        } else {
            err(line, format!("«{}» را فقط روی متغیر تغییرپذیر (var) می‌توان انجام داد", what))
        }
    }

    fn check_stmt(&mut self, s: &Stmt) -> Result<(), String> {
        match s {
            Stmt::Let { name, mutable, ty, value, line } => {
                if let Some(a) = ty {
                    self.valid_type(a, *line)?;
                }
                let t = self.check_expr_expect(value, ty.as_ref())?;
                if t == Type::Unit {
                    return err(*line, "مقدار Unit را نمی‌توان در متغیر گذاشت".to_string());
                }
                if let Some(a) = ty {
                    if *a != t {
                        return err(*line, format!("نوع اعلام‌شده {} با نوع مقدار {} نمی‌خواند", a.name(), t.name()));
                    }
                }
                self.declare(name, t, *mutable, *line)
            }
            Stmt::Assign { name, value, line } => {
                let v = match self.lookup(name) {
                    None => return err(*line, format!("متغیر «{}» تعریف نشده است", name)),
                    Some(v) => v.clone(),
                };
                let t = self.check_expr_expect(value, Some(&v.ty))?;
                if !v.mutable {
                    return err(*line, format!("متغیر «{}» تغییرناپذیر است؛ با var تعریفش کنید", name));
                }
                if v.ty != t {
                    return err(*line, format!("نمی‌توان مقدار {} را در متغیر {} گذاشت", t.name(), v.ty.name()));
                }
                Ok(())
            }
            Stmt::AssignPath { target, value, line } => {
                let tt = self.check_expr(target)?;
                match Self::place_root(target) {
                    Some(root) => {
                        if let Some(v) = self.lookup(root) {
                            if !v.mutable {
                                return err(*line, format!("متغیر «{}» تغییرناپذیر است؛ با var تعریفش کنید", root));
                            }
                        }
                    }
                    None => return err(*line, "مقصد انتساب نامعتبر است".to_string()),
                }
                let t = self.check_expr_expect(value, Some(&tt))?;
                if t != tt {
                    return err(*line, format!("نمی‌توان مقدار {} را در متغیر {} گذاشت", t.name(), tt.name()));
                }
                Ok(())
            }
            Stmt::Expr(e, _) => {
                self.check_expr(e)?;
                Ok(())
            }
            Stmt::If { branches, else_body, line } => {
                for (c, b) in branches {
                    let ct = self.check_expr(c)?;
                    if ct != Type::Bool {
                        return err(*line, format!("شرط باید Bool باشد، نه {}", ct.name()));
                    }
                    self.check_block(b)?;
                }
                if let Some(b) = else_body {
                    self.check_block(b)?;
                }
                Ok(())
            }
            Stmt::While { cond, body, line } => {
                let ct = self.check_expr(cond)?;
                if ct != Type::Bool {
                    return err(*line, format!("شرط حلقه باید Bool باشد، نه {}", ct.name()));
                }
                self.loops += 1;
                let r = self.check_block(body);
                self.loops -= 1;
                r
            }
            Stmt::For { var, start, end, body, line } => {
                let a = self.check_expr(start)?;
                let b = self.check_expr(end)?;
                if a != Type::Int || b != Type::Int {
                    return err(*line, "ابتدا و انتهای بازه‌ی for باید Int باشند".to_string());
                }
                self.loop_body(var, Type::Int, body)
            }
            Stmt::ForEach { var, iter, body, line } => {
                let it = self.check_expr(iter)?;
                let elem = match &it {
                    Type::Array(t) => (**t).clone(),
                    Type::Map(k, _) => (**k).clone(),
                    Type::Str => Type::Str,
                    other => return err(*line, format!("حلقه‌ی for روی نوع {} ممکن نیست", other.name())),
                };
                self.loop_body(var, elem, body)
            }
            Stmt::Match { subject, arms, line } => self.check_match(subject, arms, *line),
            Stmt::Return(e, line) => {
                let rt = match &self.ret {
                    None => return err(*line, "return خارج از تابع مجاز نیست".to_string()),
                    Some(r) => r.clone(),
                };
                let t = match e {
                    Some(x) => self.check_expr_expect(x, Some(&rt))?,
                    None => Type::Unit,
                };
                if t != rt {
                    return err(*line, format!("تابع باید {} برگرداند ولی {} برگردانده شد", rt.name(), t.name()));
                }
                Ok(())
            }
            Stmt::Break(line) | Stmt::Continue(line) => {
                if self.loops == 0 {
                    return err(*line, "break/continue فقط داخل حلقه مجاز است".to_string());
                }
                Ok(())
            }
        }
    }

    fn loop_body(&mut self, var: &str, ty: Type, body: &[Stmt]) -> Result<(), String> {
        let mut m = HashMap::new();
        m.insert(var.to_string(), VarInfo { ty, mutable: false });
        self.scopes.push(m);
        self.loops += 1;
        let r = self.check_block(body);
        self.loops -= 1;
        self.scopes.pop();
        r
    }

    fn check_match(&mut self, subject: &Expr, arms: &[Arm], line: usize) -> Result<(), String> {
        let st = self.check_expr(subject)?;
        let variants = match &st {
            Type::Named(n) if self.enums.contains_key(n) => Some(self.enums[n].clone()),
            Type::Option(t) => Some(vec![
                ("Some".to_string(), vec![("value".to_string(), (**t).clone())]),
                ("None".to_string(), Vec::new()),
            ]),
            Type::Result(t, e) => Some(vec![
                ("Ok".to_string(), vec![("value".to_string(), (**t).clone())]),
                ("Err".to_string(), vec![("error".to_string(), (**e).clone())]),
            ]),
            Type::Int | Type::Str | Type::Bool => None,
            other => return err(line, format!("match روی نوع {} ممکن نیست", other.name())),
        };
        let mut covered: Vec<String> = Vec::new();
        let mut wild = false;
        for arm in arms {
            let mut binds: Vec<(String, Type)> = Vec::new();
            let ok = match (&arm.pat, &st) {
                (Pattern::Wild, _) => {
                    wild = true;
                    true
                }
                (Pattern::Int(_), Type::Int) | (Pattern::Str(_), Type::Str) => true,
                (Pattern::Bool(b), Type::Bool) => {
                    covered.push(b.to_string());
                    true
                }
                (Pattern::Variant(v, names), _) => match &variants {
                    Some(vs) => match vs.iter().find(|(n, _)| n == v) {
                        Some((_, fields)) => {
                            if !names.is_empty() && names.len() != fields.len() {
                                return err(
                                    arm.line,
                                    format!("حالت «{}»: تعداد مقدارهای لازم {}، داده‌شده {}", v, fields.len(), names.len()),
                                );
                            }
                            for (b, (_, t)) in names.iter().zip(fields.iter()) {
                                if b != "_" {
                                    binds.push((b.clone(), t.clone()));
                                }
                            }
                            covered.push(v.clone());
                            true
                        }
                        None => return err(arm.line, format!("شمارش «{}» حالتی به نام «{}» ندارد", st.name(), v)),
                    },
                    None => false,
                },
                _ => false,
            };
            if !ok {
                let p = match &arm.pat {
                    Pattern::Int(i) => i.to_string(),
                    Pattern::Str(s) => format!("\"{}\"", s),
                    Pattern::Bool(b) => b.to_string(),
                    Pattern::Variant(v, _) => v.clone(),
                    Pattern::Wild => "_".into(),
                };
                return err(arm.line, format!("الگوی «{}» با نوع {} نمی‌خواند", p, st.name()));
            }
            let mut scope = HashMap::new();
            for (b, t) in binds {
                scope.insert(b, VarInfo { ty: t, mutable: false });
            }
            self.scopes.push(scope);
            let r = self.check_block(&arm.body);
            self.scopes.pop();
            r?;
        }
        if !wild {
            match (&variants, &st) {
                (Some(vs), _) => {
                    let missing: Vec<String> =
                        vs.iter().map(|(n, _)| n.clone()).filter(|n| !covered.contains(n)).collect();
                    if !missing.is_empty() {
                        return err(line, format!("match کامل نیست؛ این حالت‌ها پوشش داده نشده‌اند: {}", missing.join(", ")));
                    }
                }
                (None, Type::Bool) if covered.contains(&"true".to_string()) && covered.contains(&"false".to_string()) => {}
                _ => return err(line, format!("match روی {} به شاخه‌ی _ نیاز دارد", st.name())),
            }
        }
        Ok(())
    }

    fn check_expr(&mut self, e: &Expr) -> Result<Type, String> {
        self.check_expr_expect(e, None)
    }

    /// متدهای داخلی فهرست و Map
    fn builtin_method(&self, bt: &Type, m: &str) -> Option<MethodSig> {
        let i = Type::Int;
        match bt {
            Type::Array(t) => {
                let t = (**t).clone();
                let arr = bt.clone();
                Some(match m {
                    "len" => (vec![], i, false),
                    "push" => (vec![t], Type::Unit, true),
                    "pop" => (vec![], t, true),
                    "insert" => (vec![i, t], Type::Unit, true),
                    "remove_at" => (vec![i], t, true),
                    "clear" => (vec![], Type::Unit, true),
                    "contains" => (vec![t], Type::Bool, false),
                    "index_of" => (vec![t], i, false),
                    "reversed" => (vec![], arr, false),
                    "sorted" if matches!(t, Type::Int | Type::Float | Type::Str) => (vec![], arr, false),
                    "slice" => (vec![i.clone(), i], arr, false),
                    "join" if t == Type::Str => (vec![Type::Str], Type::Str, false),
                    _ => return None,
                })
            }
            Type::Option(t) => {
                let t = (**t).clone();
                Some(match m {
                    "is_some" | "is_none" => (vec![], Type::Bool, false),
                    "unwrap" => (vec![], t, false),
                    "unwrap_or" => (vec![t.clone()], t, false),
                    _ => return None,
                })
            }
            Type::Result(t, _) => {
                let t = (**t).clone();
                Some(match m {
                    "is_ok" | "is_err" => (vec![], Type::Bool, false),
                    "unwrap" => (vec![], t, false),
                    "unwrap_or" => (vec![t.clone()], t, false),
                    _ => return None,
                })
            }
            Type::Map(k, v) => {
                let (k, v) = ((**k).clone(), (**v).clone());
                Some(match m {
                    "len" => (vec![], i, false),
                    "has" => (vec![k], Type::Bool, false),
                    "get" => (vec![k, v.clone()], v, false),
                    "keys" => (vec![], Type::Array(Box::new(k)), false),
                    "values" => (vec![], Type::Array(Box::new(v)), false),
                    "remove" => (vec![k], Type::Unit, true),
                    "clear" => (vec![], Type::Unit, true),
                    _ => return None,
                })
            }
            _ => None,
        }
    }

    /// آرگومان‌ها را با پارامترها (به ترتیب یا با نام) جفت و نوعشان را بررسی می‌کند
    fn check_args(
        &mut self,
        what: &str,
        params: &[Type],
        names: &[String],
        args: &[(Option<String>, Expr)],
        line: usize,
    ) -> Result<(), String> {
        if params.len() != args.len() {
            return err(line, format!("تابع «{}» {} آرگومان می‌خواهد ولی {} داده شد", what, params.len(), args.len()));
        }
        let mut used = vec![false; params.len()];
        for (pos, (name, a)) in args.iter().enumerate() {
            let idx = match name {
                Some(n) => match names.iter().position(|x| x == n) {
                    Some(i) => i,
                    None => return err(line, format!("ساختار «{}» فیلدی به نام «{}» ندارد", what, n)),
                },
                None => pos,
            };
            if used[idx] {
                return err(line, format!("آرگومان «{}» تکراری است", names.get(idx).cloned().unwrap_or_default()));
            }
            used[idx] = true;
            let t = self.check_expr_expect(a, Some(&params[idx]))?;
            if t != params[idx] {
                return err(
                    line,
                    format!("آرگومان {} تابع «{}» باید {} باشد ولی {} است", idx + 1, what, params[idx].name(), t.name()),
                );
            }
        }
        Ok(())
    }

    fn is_type_name(&self, e: &Expr) -> Option<String> {
        if let Expr::Var(n, _) = e {
            if self.lookup(n).is_none() && (self.enums.contains_key(n) || self.structs.contains_key(n)) {
                return Some(n.clone());
            }
        }
        None
    }

    fn enum_variant(&self, en: &str, v: &str, line: usize) -> Result<Vec<(String, Type)>, String> {
        match self.enums.get(en).and_then(|vs| vs.iter().find(|(n, _)| n == v)) {
            Some((_, f)) => Ok(f.clone()),
            None => err(line, format!("شمارش «{}» حالتی به نام «{}» ندارد", en, v)),
        }
    }

    fn check_expr_expect(&mut self, e: &Expr, expect: Option<&Type>) -> Result<Type, String> {
        match e {
            Expr::Int(_) => Ok(Type::Int),
            Expr::Float(_) => Ok(Type::Float),
            Expr::Bool(_) => Ok(Type::Bool),
            Expr::Str(_) => Ok(Type::Str),
            Expr::Var(name, line) => match self.lookup(name) {
                Some(v) => Ok(v.ty.clone()),
                None if name == "None" => match expect {
                    Some(t @ Type::Option(_)) => Ok(t.clone()),
                    _ => err(*line, format!("نوع None معلوم نیست؛ نوعش را بنویسید، مثلاً {}", "let x: Option[Int] = None")),
                },
                // نام تابع به‌عنوان مقدار
                None if self.funcs.contains_key(name) => {
                    let s = &self.funcs[name];
                    Ok(Type::Func(s.params.clone(), Box::new(s.ret.clone())))
                }
                None => err(*line, format!("متغیر «{}» تعریف نشده است", name)),
            },
            Expr::Lambda(params, body, line) => {
                let (eps, eret) = match expect {
                    Some(Type::Func(ps, r)) if ps.len() == params.len() => (Some(ps.clone()), Some((**r).clone())),
                    _ => (None, None),
                };
                let mut scope = HashMap::new();
                let mut ptypes = Vec::new();
                for (i, (n, t)) in params.iter().enumerate() {
                    let ty = match (t, &eps) {
                        (Some(t), _) => {
                            self.valid_type(t, *line)?;
                            t.clone()
                        }
                        (None, Some(ps)) => ps[i].clone(),
                        (None, None) => {
                            return err(*line, format!("نوع پارامتر «{}» معلوم نیست؛ نوعش را بنویسید، مثلاً (x: Int) => x", n))
                        }
                    };
                    ptypes.push(ty.clone());
                    scope.insert(n.clone(), VarInfo { ty, mutable: false });
                }
                self.scopes.push(scope);
                let r = self.check_expr_expect(body, eret.as_ref());
                self.scopes.pop();
                Ok(Type::Func(ptypes, Box::new(r?)))
            }
            Expr::Try(inner, line) => {
                let it = self.check_expr(inner)?;
                let ret = self.ret.clone();
                match (&it, &ret) {
                    (Type::Option(t), Some(Type::Option(_))) => Ok((**t).clone()),
                    (Type::Result(t, e), Some(Type::Result(_, fe))) => {
                        if e != fe {
                            return err(*line, format!("نوع خطای ? ({}) با نوع خطای تابع ({}) نمی‌خواند", e.name(), fe.name()));
                        }
                        Ok((**t).clone())
                    }
                    (Type::Option(_), _) | (Type::Result(_, _), _) => {
                        err(*line, "? فقط درون تابعی مجاز است که Option یا Result برمی‌گرداند".to_string())
                    }
                    _ => err(*line, format!("? روی نوع {} ممکن نیست", it.name())),
                }
            }
            Expr::Unary(op, x, line) => {
                let t = self.check_expr(x)?;
                match (*op, &t) {
                    (UnOp::Neg, Type::Int) | (UnOp::Neg, Type::Float) => Ok(t),
                    (UnOp::Not, Type::Bool) => Ok(Type::Bool),
                    (UnOp::BitNot, Type::Int) => Ok(Type::Int),
                    _ => err(*line, format!("عملگر روی نوع {} قابل استفاده نیست", t.name())),
                }
            }
            Expr::Binary(op, l, r, line) => {
                let a = self.check_expr(l)?;
                let b = self.check_expr_expect(r, Some(&a))?;
                if a != b {
                    return err(
                        *line,
                        format!(
                            "نوع دو طرف عملگر یکی نیست: {} و {} (تبدیل خودکار وجود ندارد؛ از int() یا float() استفاده کنید)",
                            a.name(),
                            b.name()
                        ),
                    );
                }
                let bad = |what: &str| -> Result<Type, String> {
                    err(*line, format!("عملگر {} روی نوع {} تعریف نشده است", what, a.name()))
                };
                match *op {
                    BinOp::Add => match a {
                        Type::Int | Type::Float | Type::Str | Type::Array(_) => Ok(a),
                        _ => bad("+"),
                    },
                    BinOp::Sub | BinOp::Mul | BinOp::Div => match a {
                        Type::Int | Type::Float => Ok(a),
                        _ => bad(match *op {
                            BinOp::Sub => "-",
                            BinOp::Mul => "*",
                            _ => "/",
                        }),
                    },
                    BinOp::Rem => match a {
                        Type::Int | Type::Float => Ok(a),
                        _ => bad("%"),
                    },
                    BinOp::Eq | BinOp::Ne => {
                        if a == Type::Unit {
                            bad("==")
                        } else {
                            Ok(Type::Bool)
                        }
                    }
                    BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => match a {
                        Type::Int | Type::Float | Type::Str => Ok(Type::Bool),
                        _ => bad("مقایسه"),
                    },
                    BinOp::And | BinOp::Or => match a {
                        Type::Bool => Ok(Type::Bool),
                        _ => bad("and/or"),
                    },
                    BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor | BinOp::Shl | BinOp::Shr => match a {
                        Type::Int => Ok(a),
                        _ => bad(match *op {
                            BinOp::BitAnd => "&",
                            BinOp::BitOr => "|",
                            BinOp::BitXor => "^",
                            BinOp::Shl => "<<",
                            _ => ">>",
                        }),
                    },
                }
            }
            Expr::Array(items, line) => {
                if items.is_empty() {
                    return match expect {
                        Some(t @ Type::Array(_)) => Ok(t.clone()),
                        _ => err(*line, "فهرست خالی نوع ندارد؛ نوعش را بنویسید، مثلاً let xs: [Int] = []".to_string()),
                    };
                }
                let inner = match expect {
                    Some(Type::Array(t)) => Some((**t).clone()),
                    _ => None,
                };
                let first = self.check_expr_expect(&items[0], inner.as_ref())?;
                for it in &items[1..] {
                    let t = self.check_expr_expect(it, Some(&first))?;
                    if t != first {
                        return err(*line, format!("عضوهای فهرست باید هم‌نوع باشند: {} و {}", first.name(), t.name()));
                    }
                }
                Ok(Type::Array(Box::new(first)))
            }
            Expr::MapLit(pairs, line) => {
                if pairs.is_empty() {
                    return match expect {
                        Some(t @ Type::Map(_, _)) => Ok(t.clone()),
                        _ => err(*line, format!("Map خالی نوع ندارد؛ نوعش را بنویسید، مثلاً {}", "let m: Map[Str, Int] = {}")),
                    };
                }
                let (ek, ev) = match expect {
                    Some(Type::Map(k, v)) => (Some((**k).clone()), Some((**v).clone())),
                    _ => (None, None),
                };
                let k0 = self.check_expr_expect(&pairs[0].0, ek.as_ref())?;
                let v0 = self.check_expr_expect(&pairs[0].1, ev.as_ref())?;
                if !matches!(k0, Type::Int | Type::Str | Type::Bool) {
                    return err(*line, format!("کلید Map باید Int، Str یا Bool باشد، نه {}", k0.name()));
                }
                for (k, v) in &pairs[1..] {
                    let kt = self.check_expr_expect(k, Some(&k0))?;
                    let vt = self.check_expr_expect(v, Some(&v0))?;
                    if kt != k0 || vt != v0 {
                        let want = format!("{}: {}", k0.name(), v0.name());
                        let got = format!("{}: {}", kt.name(), vt.name());
                        return err(*line, format!("عضوهای فهرست باید هم‌نوع باشند: {} و {}", want, got));
                    }
                }
                Ok(Type::Map(Box::new(k0), Box::new(v0)))
            }
            Expr::Index(base, idx, line) => {
                let bt = self.check_expr(base)?;
                match &bt {
                    Type::Array(t) => {
                        let it = self.check_expr(idx)?;
                        if it != Type::Int {
                            return err(*line, format!("اندیس باید Int باشد، نه {}", it.name()));
                        }
                        Ok((**t).clone())
                    }
                    Type::Str => {
                        let it = self.check_expr(idx)?;
                        if it != Type::Int {
                            return err(*line, format!("اندیس باید Int باشد، نه {}", it.name()));
                        }
                        Ok(Type::Str)
                    }
                    Type::Map(k, v) => {
                        let kt = self.check_expr_expect(idx, Some(k))?;
                        if kt != **k {
                            return err(*line, format!("کلید Map باید {} باشد، نه {}", k.name(), kt.name()));
                        }
                        Ok((**v).clone())
                    }
                    other => err(*line, format!("نوع {} اندیس‌پذیر نیست", other.name())),
                }
            }
            Expr::Field(base, f, line) => {
                if let Some(tn) = self.is_type_name(base) {
                    // Shape.Empty
                    let fields = self.enum_variant(&tn, f, *line)?;
                    if !fields.is_empty() {
                        return err(*line, format!("حالت «{}»: تعداد مقدارهای لازم {}، داده‌شده {}", f, fields.len(), 0));
                    }
                    return Ok(Type::Named(tn));
                }
                let bt = self.check_expr(base)?;
                if let Type::App(n, xs) = &bt {
                    let tps = self.struct_tparams.get(n).cloned().unwrap_or_default();
                    let m: Subst = tps.into_iter().zip(xs.iter().cloned()).collect();
                    if let Some(fields) = self.structs.get(n) {
                        return match fields.iter().find(|(x, _)| x == f) {
                            Some((_, t)) => Ok(subst(t, &m)),
                            None => err(*line, format!("ساختار «{}» فیلدی به نام «{}» ندارد", n, f)),
                        };
                    }
                }
                if let Type::Named(n) = &bt {
                    if let Some(fields) = self.structs.get(n) {
                        return match fields.iter().find(|(x, _)| x == f) {
                            Some((_, t)) => Ok(t.clone()),
                            None => err(*line, format!("ساختار «{}» فیلدی به نام «{}» ندارد", n, f)),
                        };
                    }
                }
                err(*line, format!("نوع {} فیلد ندارد", bt.name()))
            }
            Expr::Method(base, m, args, line) => self.check_method(base, m, args, *line),
            Expr::CallNamed(name, args, line) => {
                if self.structs.contains_key(name) {
                    return self.construct(name, args, expect, *line);
                }
                match self.funcs.get(name).cloned() {
                    Some(s) if !s.tparams.is_empty() => {
                        self.check_generic(name, &s.params, &s.names, &s.tparams, &s.ret, &[], args, Subst::new(), *line)
                    }
                    Some(s) => {
                        let (p, n, r) = (s.params.clone(), s.names.clone(), s.ret.clone());
                        self.check_args(name, &p, &n, args, *line)?;
                        Ok(r)
                    }
                    None => err(*line, format!("تابع «{}» تعریف نشده است", name)),
                }
            }
            Expr::Call(name, args, line) => {
                // متغیری که تابع در آن است
                if let Some(v) = self.lookup(name).cloned() {
                    return match &v.ty {
                        Type::Func(ps, r) => {
                            let named: Vec<(Option<String>, Expr)> = args.iter().map(|a| (None, a.clone())).collect();
                            let names: Vec<String> = (1..=ps.len()).map(|i| i.to_string()).collect();
                            self.check_args(name, ps, &names, &named, *line)?;
                            Ok((**r).clone())
                        }
                        _ => err(*line, format!("«{}» تابع نیست و نمی‌توان صدایش زد", name)),
                    };
                }
                if matches!(name.as_str(), "Some" | "Ok" | "Err") && args.len() == 1 {
                    return match (name.as_str(), expect) {
                        ("Some", Some(Type::Option(t))) => {
                            let a = self.check_expr_expect(&args[0], Some(t))?;
                            Ok(Type::Option(Box::new(a)))
                        }
                        ("Some", _) => {
                            let a = self.check_expr(&args[0])?;
                            Ok(Type::Option(Box::new(a)))
                        }
                        ("Ok", Some(Type::Result(t, e))) => {
                            let a = self.check_expr_expect(&args[0], Some(t))?;
                            Ok(Type::Result(Box::new(a), e.clone()))
                        }
                        ("Err", Some(Type::Result(t, e))) => {
                            let a = self.check_expr_expect(&args[0], Some(e))?;
                            Ok(Type::Result(t.clone(), Box::new(a)))
                        }
                        _ => err(*line, format!("نوع کامل Result معلوم نیست؛ نوعش را بنویسید، مثلاً {}", "let r: Result[Int, Str] = Ok(1)")),
                    };
                }
                if self.structs.contains_key(name) {
                    let named: Vec<(Option<String>, Expr)> = args.iter().map(|a| (None, a.clone())).collect();
                    return self.construct(name, &named, expect, *line);
                }
                // تابع کاربر: آرگومان‌ها با نوع پارامترها (تا تابع بی‌نام نوعش را از امضا بگیرد)
                if !is_builtin(name) {
                    if let Some(sig) = self.funcs.get(name).cloned() {
                        let named: Vec<(Option<String>, Expr)> = args.iter().map(|a| (None, a.clone())).collect();
                        if !sig.tparams.is_empty() {
                            return self.check_generic(name, &sig.params, &sig.names, &sig.tparams, &sig.ret, &[], &named, Subst::new(), *line);
                        }
                        self.check_args(name, &sig.params, &sig.names, &named, *line)?;
                        return Ok(sig.ret);
                    }
                }
                let mut ts = Vec::new();
                for a in args {
                    ts.push(self.check_expr(a)?);
                }
                match name.as_str() {
                    "print" => {
                        if ts.iter().any(|t| *t == Type::Unit) {
                            return err(*line, "نمی‌توان مقدار Unit را چاپ کرد".to_string());
                        }
                        Ok(Type::Unit)
                    }
                    "len" => {
                        if matches!(ts.as_slice(), [Type::Str] | [Type::Array(_)] | [Type::Map(_, _)]) {
                            Ok(Type::Int)
                        } else {
                            err(*line, "len فقط یک آرگومان Str می‌گیرد".to_string())
                        }
                    }
                    "str" => {
                        if matches!(ts.as_slice(), [t] if *t != Type::Unit) {
                            Ok(Type::Str)
                        } else {
                            err(*line, "str دقیقاً یک آرگومان (غیر Unit) می‌گیرد".to_string())
                        }
                    }
                    "int" => {
                        if matches!(ts.as_slice(), [Type::Int] | [Type::Float] | [Type::Bool] | [Type::Str]) {
                            Ok(Type::Int)
                        } else {
                            err(*line, "int یک آرگومان Int/Float/Bool/Str می‌گیرد".to_string())
                        }
                    }
                    "float" => {
                        if matches!(ts.as_slice(), [Type::Int] | [Type::Float] | [Type::Str]) {
                            Ok(Type::Float)
                        } else {
                            err(*line, "float یک آرگومان Int/Float/Str می‌گیرد".to_string())
                        }
                    }
                    _ if crate::builtins::find(name).is_some() => {
                        let b = crate::builtins::find(name).unwrap();
                        if b.params.len() != ts.len() {
                            return err(
                                *line,
                                format!("تابع داخلی «{}» {} آرگومان می‌خواهد ولی {} داده شد", name, b.params.len(), ts.len()),
                            );
                        }
                        for (i, (want, got)) in b.params.iter().zip(ts.iter()).enumerate() {
                            if want != got {
                                return err(
                                    *line,
                                    format!("آرگومان {} تابع «{}» باید {} باشد ولی {} است", i + 1, name, want.name(), got.name()),
                                );
                            }
                        }
                        Ok(b.ret.clone())
                    }
                    _ => {
                        let sig = match self.funcs.get(name) {
                            Some(s) => s,
                            None => return err(*line, format!("تابع «{}» تعریف نشده است", name)),
                        };
                        if sig.params.len() != ts.len() {
                            return err(
                                *line,
                                format!("تابع «{}» {} آرگومان می‌خواهد ولی {} داده شد", name, sig.params.len(), ts.len()),
                            );
                        }
                        for (i, (want, got)) in sig.params.iter().zip(ts.iter()).enumerate() {
                            if want != got {
                                return err(
                                    *line,
                                    format!("آرگومان {} تابع «{}» باید {} باشد ولی {} است", i + 1, name, want.name(), got.name()),
                                );
                            }
                        }
                        Ok(sig.ret.clone())
                    }
                }
            }
        }
    }

    fn check_method(&mut self, base: &Expr, m: &str, args: &[(Option<String>, Expr)], line: usize) -> Result<Type, String> {
        // Shape.Circle(r: 2.0)
        if let Some(tn) = self.is_type_name(base) {
            let fields = self.enum_variant(&tn, m, line)?;
            let types: Vec<Type> = fields.iter().map(|(_, t)| t.clone()).collect();
            let names: Vec<String> = fields.iter().map(|(n, _)| n.clone()).collect();
            if types.len() != args.len() {
                return err(line, format!("حالت «{}»: تعداد مقدارهای لازم {}، داده‌شده {}", m, types.len(), args.len()));
            }
            self.check_args(m, &types, &names, args, line)?;
            return Ok(Type::Named(tn));
        }
        let bt = self.check_expr(base)?;
        // توابع مرتبه‌بالا روی فهرست: نوع خروجی map از خود تابع داده‌شده می‌آید
        if let Type::Array(t) = &bt {
            let t = (**t).clone();
            let pred = Type::Func(vec![t.clone()], Box::new(Type::Bool));
            let one = |c: &mut Self, want: Type| -> Result<Type, String> {
                if args.len() != 1 {
                    return err(line, format!("تابع «{}» {} آرگومان می‌خواهد ولی {} داده شد", m, 1, args.len()));
                }
                c.check_expr_expect(&args[0].1, Some(&want))
            };
            match m {
                "map" => {
                    let ft = one(self, Type::Func(vec![t.clone()], Box::new(Type::Unit)))?;
                    return match ft {
                        Type::Func(ps, r) if ps == vec![t.clone()] && *r != Type::Unit => Ok(Type::Array(r)),
                        other => err(line, format!("آرگومان {} تابع «{}» باید {} باشد ولی {} است", 1, m, "Fn(".to_string() + &t.name() + ") -> ...", other.name())),
                    };
                }
                "filter" | "any" | "all" | "find" => {
                    let ft = one(self, pred.clone())?;
                    if ft != pred {
                        return err(line, format!("آرگومان {} تابع «{}» باید {} باشد ولی {} است", 1, m, pred.name(), ft.name()));
                    }
                    return Ok(match m {
                        "filter" => bt.clone(),
                        "find" => Type::Option(Box::new(t)),
                        _ => Type::Bool,
                    });
                }
                "reduce" => {
                    if args.len() != 2 {
                        return err(line, format!("تابع «{}» {} آرگومان می‌خواهد ولی {} داده شد", m, 2, args.len()));
                    }
                    let acc = self.check_expr(&args[0].1)?;
                    let want = Type::Func(vec![acc.clone(), t], Box::new(acc.clone()));
                    let ft = self.check_expr_expect(&args[1].1, Some(&want))?;
                    if ft != want {
                        return err(line, format!("آرگومان {} تابع «{}» باید {} باشد ولی {} است", 2, m, want.name(), ft.name()));
                    }
                    return Ok(acc);
                }
                _ => {}
            }
        }
        // متد impl روی نوع (Circle.area، Int.show، ...)
        let key = format!("{}.{}", type_key(&bt), m);
        if let Some(sig) = self.funcs.get(&key).cloned() {
            if sig.tparams.is_empty() {
                self.check_args(m, &sig.params[1..], &sig.names[1..], args, line)?;
                return Ok(sig.ret);
            }
            return self.check_generic(m, &sig.params, &sig.names, &sig.tparams, &sig.ret, &[bt.clone()], args, Subst::new(), line);
        }
        // متد رابط روی پارامتر نوع محدودشده (T: Shape)
        if let Type::Param(tp) = &bt {
            let bounds = self.tparams.get(tp).cloned().unwrap_or_default();
            for b in bounds {
                if let Some((_, ps, r)) = self.traits.get(&b).and_then(|ms| ms.iter().find(|(n, _, _)| n == m)).cloned() {
                    let mut sm = Subst::new();
                    sm.insert("Self".into(), bt.clone());
                    let ps: Vec<Type> = ps.iter().map(|t| subst(t, &sm)).collect();
                    let names: Vec<String> = (1..=ps.len()).map(|i| i.to_string()).collect();
                    self.check_args(m, &ps, &names, args, line)?;
                    return Ok(subst(&r, &sm));
                }
            }
        }
        if let Some((params, ret, mutating)) = self.builtin_method(&bt, m) {
            if mutating {
                self.require_mutable_place(base, m, line)?;
            }
            let names: Vec<String> = (0..params.len()).map(|i| format!("{}", i + 1)).collect();
            self.check_args(m, &params, &names, args, line)?;
            return Ok(ret);
        }
        // فراخوانی یکسان: x.f(a) همان f(x, a) است (تابع کاربر یا تابع داخلی)
        if let Some(sig) = self.funcs.get(m).cloned() {
            if !sig.tparams.is_empty() && sig.params.first().map(|p| unify(p, &bt, &mut Subst::new())).unwrap_or(false) {
                return self.check_generic(m, &sig.params, &sig.names, &sig.tparams, &sig.ret, &[bt.clone()], args, Subst::new(), line);
            }
            if sig.params.first() == Some(&bt) {
                let (p, n, r) = (sig.params[1..].to_vec(), sig.names[1..].to_vec(), sig.ret.clone());
                self.check_args(m, &p, &n, args, line)?;
                return Ok(r);
            }
        }
        if let Some(b) = crate::builtins::find(m) {
            if b.params.first() == Some(&bt) {
                let names: Vec<String> = (0..b.params.len() - 1).map(|i| format!("{}", i + 2)).collect();
                self.check_args(m, &b.params[1..], &names, args, line)?;
                return Ok(b.ret.clone());
            }
        }
        if m == "len" && bt == Type::Str && args.is_empty() {
            return Ok(Type::Int);
        }
        err(line, format!("نوع {} متدی به نام «{}» ندارد", bt.name(), m))
    }
}
