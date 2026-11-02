use crate::ast::*;
use std::collections::HashMap;

struct Sig {
    params: Vec<Type>,
    ret: Type,
}

struct VarInfo {
    ty: Type,
    mutable: bool,
}

struct Checker {
    funcs: HashMap<String, Sig>,
    globals: HashMap<String, VarInfo>,
    scopes: Vec<HashMap<String, VarInfo>>,
    ret: Option<Type>,
    loops: usize,
}

fn err<T>(line: usize, msg: String) -> Result<T, String> {
    Err(format!("خطا [خط {}]: {}", line, msg))
}

pub fn is_builtin(name: &str) -> bool {
    matches!(name, "print" | "len" | "str" | "int" | "float") || crate::builtins::find(name).is_some()
}

fn stmt_returns(s: &Stmt) -> bool {
    match s {
        Stmt::Return(_, _) => true,
        Stmt::If { branches, else_body, .. } => match else_body {
            Some(eb) => branches.iter().all(|(_, b)| always_returns(b)) && always_returns(eb),
            None => false,
        },
        _ => false,
    }
}

fn always_returns(stmts: &[Stmt]) -> bool {
    stmts.iter().any(stmt_returns)
}

pub fn check_program(p: &Program) -> Result<(), String> {
    let mut c = Checker {
        funcs: HashMap::new(),
        globals: HashMap::new(),
        scopes: vec![HashMap::new()],
        ret: None,
        loops: 0,
    };
    for f in &p.funcs {
        if is_builtin(&f.name) {
            return err(f.line, format!("نام «{}» برای تابع داخلی رزرو شده است", f.name));
        }
        if c.funcs.contains_key(&f.name) {
            return err(f.line, format!("تابع «{}» دوباره تعریف شده است", f.name));
        }
        c.funcs.insert(
            f.name.clone(),
            Sig {
                params: f.params.iter().map(|q| q.ty).collect(),
                ret: f.ret,
            },
        );
    }
    // متغیرهای سراسری به ترتیب؛ مقدار اولیه فقط سراسری‌های قبلی و توابع را می‌بیند
    for g in &p.globals {
        c.scopes = vec![HashMap::new()];
        let t = c.check_expr(&g.value)?;
        if t == Type::Unit {
            return err(g.line, "مقدار Unit را نمی‌توان در متغیر گذاشت".to_string());
        }
        if let Some(a) = g.ty {
            if a != t {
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
    fn check_func(&mut self, f: &Func) -> Result<(), String> {
        self.scopes = vec![HashMap::new()];
        for q in &f.params {
            if self.scopes[0].contains_key(&q.name) {
                return err(f.line, format!("پارامتر «{}» تکراری است", q.name));
            }
            self.scopes[0].insert(q.name.clone(), VarInfo { ty: q.ty, mutable: false });
        }
        self.ret = Some(f.ret);
        self.loops = 0;
        self.check_stmts(&f.body)?;
        if f.ret != Type::Unit && !always_returns(&f.body) {
            return err(
                f.line,
                format!("تابع «{}» باید در همه‌ی مسیرها مقدار {} برگرداند", f.name, f.ret.name()),
            );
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

    fn check_stmt(&mut self, s: &Stmt) -> Result<(), String> {
        match s {
            Stmt::Let { name, mutable, ty, value, line } => {
                let t = self.check_expr(value)?;
                if t == Type::Unit {
                    return err(*line, "مقدار Unit را نمی‌توان در متغیر گذاشت".to_string());
                }
                if let Some(a) = ty {
                    if *a != t {
                        return err(
                            *line,
                            format!("نوع اعلام‌شده {} با نوع مقدار {} نمی‌خواند", a.name(), t.name()),
                        );
                    }
                }
                let scope = self.scopes.last_mut().unwrap();
                if scope.contains_key(name) {
                    return err(*line, format!("متغیر «{}» در همین محدوده قبلاً تعریف شده است", name));
                }
                scope.insert(name.clone(), VarInfo { ty: t, mutable: *mutable });
                Ok(())
            }
            Stmt::Assign { name, value, line } => {
                let t = self.check_expr(value)?;
                match self.lookup(name) {
                    None => err(*line, format!("متغیر «{}» تعریف نشده است", name)),
                    Some(v) => {
                        if !v.mutable {
                            return err(
                                *line,
                                format!("متغیر «{}» تغییرناپذیر است؛ با var تعریفش کنید", name),
                            );
                        }
                        if v.ty != t {
                            return err(
                                *line,
                                format!("نمی‌توان مقدار {} را در متغیر {} گذاشت", t.name(), v.ty.name()),
                            );
                        }
                        Ok(())
                    }
                }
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
                let mut m = HashMap::new();
                m.insert(var.clone(), VarInfo { ty: Type::Int, mutable: false });
                self.scopes.push(m);
                self.loops += 1;
                let r = self.check_block(body);
                self.loops -= 1;
                self.scopes.pop();
                r
            }
            Stmt::Return(e, line) => {
                let rt = match self.ret {
                    None => return err(*line, "return خارج از تابع مجاز نیست".to_string()),
                    Some(r) => r,
                };
                let t = match e {
                    Some(x) => self.check_expr(x)?,
                    None => Type::Unit,
                };
                if t != rt {
                    return err(
                        *line,
                        format!("تابع باید {} برگرداند ولی {} برگردانده شد", rt.name(), t.name()),
                    );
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

    fn check_expr(&mut self, e: &Expr) -> Result<Type, String> {
        match e {
            Expr::Int(_) => Ok(Type::Int),
            Expr::Float(_) => Ok(Type::Float),
            Expr::Bool(_) => Ok(Type::Bool),
            Expr::Str(_) => Ok(Type::Str),
            Expr::Var(name, line) => match self.lookup(name) {
                Some(v) => Ok(v.ty),
                None => err(*line, format!("متغیر «{}» تعریف نشده است", name)),
            },
            Expr::Unary(op, x, line) => {
                let t = self.check_expr(x)?;
                match (*op, t) {
                    (UnOp::Neg, Type::Int) | (UnOp::Neg, Type::Float) => Ok(t),
                    (UnOp::Not, Type::Bool) => Ok(Type::Bool),
                    _ => err(*line, format!("عملگر روی نوع {} قابل استفاده نیست", t.name())),
                }
            }
            Expr::Binary(op, l, r, line) => {
                let a = self.check_expr(l)?;
                let b = self.check_expr(r)?;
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
                        Type::Int | Type::Float | Type::Str => Ok(a),
                        _ => bad("+"),
                    },
                    BinOp::Sub => match a {
                        Type::Int | Type::Float => Ok(a),
                        _ => bad("-"),
                    },
                    BinOp::Mul => match a {
                        Type::Int | Type::Float => Ok(a),
                        _ => bad("*"),
                    },
                    BinOp::Div => match a {
                        Type::Int | Type::Float => Ok(a),
                        _ => bad("/"),
                    },
                    BinOp::Rem => match a {
                        Type::Int => Ok(a),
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
                }
            }
            Expr::Call(name, args, line) => {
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
                        if matches!(ts.as_slice(), [Type::Str]) {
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
                        if matches!(
                            ts.as_slice(),
                            [Type::Int] | [Type::Float] | [Type::Bool] | [Type::Str]
                        ) {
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
                        Ok(b.ret)
                    }
                    _ => {
                        let sig = match self.funcs.get(name) {
                            Some(s) => s,
                            None => {
                                return err(*line, format!("تابع «{}» تعریف نشده است", name));
                            }
                        };
                        if sig.params.len() != ts.len() {
                            return err(
                                *line,
                                format!(
                                    "تابع «{}» {} آرگومان می‌خواهد ولی {} داده شد",
                                    name,
                                    sig.params.len(),
                                    ts.len()
                                ),
                            );
                        }
                        for (i, (want, got)) in sig.params.iter().zip(ts.iter()).enumerate() {
                            if want != got {
                                return err(
                                    *line,
                                    format!(
                                        "آرگومان {} تابع «{}» باید {} باشد ولی {} است",
                                        i + 1,
                                        name,
                                        want.name(),
                                        got.name()
                                    ),
                                );
                            }
                        }
                        Ok(sig.ret)
                    }
                }
            }
        }
    }
}
