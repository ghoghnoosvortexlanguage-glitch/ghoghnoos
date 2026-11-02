// زبان ققنوس — مجوز ققنوس (LICENSE).
//! انتقال مالکیت در آخرین استفاده (D-062): خواندن متغیر محلی‌ای که بعدش دیگر خوانده نمی‌شود، ارجاعش را
//! منتقل می‌کند (بدون rc++ و خانه صفر می‌شود)، تا مقداری که به تابع داده یا در متغیر دیگری گذاشته می‌شود
//! صاحب دوم نداشته باشد و تغییر درجا (بدون کپی) بماند.
//! دو قاعده (هر دو محافظه‌کار؛ شک = بدون انتقال):
//! ۱) `x = E` که E دقیقاً یک بار x را می‌خواند (نه درون تابع بی‌نام): مقدار قدیم x به‌هرحال کنار گذاشته می‌شود.
//! ۲) آخرین خواندن متنیِ نام در بدنه، اگر در همان «واحد» (یک دستور ساده یا سرآیند یک دستور مرکب) تنها بار باشد،
//!    و دقیقاً درون همان حلقه‌هایی باشد که هر تعریف آن نام (پارامتر، let، متغیر حلقه، الگو) در آن است.
//! ۳) خواندنِ تنها‌بارِ نام در یک `return`: تابع بلافاصله تمام می‌شود.

use crate::ast::*;
use std::collections::{HashMap, HashSet};

struct Occ {
    ptr: usize,
    loops: Vec<usize>,
    unit: usize,
    movable: bool,
}

#[derive(Default)]
struct Walk {
    loops: Vec<usize>,
    next_loop: usize,
    unit: usize,
    in_lambda: usize,
    occ: HashMap<String, Vec<Occ>>,
    decls: HashMap<String, Vec<Vec<usize>>>,
    returns: HashSet<usize>,
    moves: HashSet<usize>,
}

/// بدنه‌ی یک تابع (پارامترها + دستورها)
pub fn of_body(params: &[String], body: &[Stmt]) -> HashSet<usize> {
    let mut w = Walk::default();
    for p in params {
        w.decl(p);
    }
    w.stmts(body);
    w.finish()
}

/// بدنه‌ی تابع بی‌نام (یک عبارت)
pub fn of_lambda(params: &[String], body: &Expr) -> HashSet<usize> {
    let mut w = Walk::default();
    for p in params {
        w.decl(p);
    }
    w.unit += 1;
    w.expr(body, true);
    w.finish()
}

impl Walk {
    fn decl(&mut self, n: &str) {
        self.decls.entry(n.to_string()).or_default().push(self.loops.clone());
    }

    fn finish(mut self) -> HashSet<usize> {
        for occs in self.occ.values() {
            for o in occs {
                if o.movable && self.returns.contains(&o.unit) && occs.iter().filter(|x| x.unit == o.unit).count() == 1 {
                    self.moves.insert(o.ptr);
                }
            }
        }
        for (name, occs) in &self.occ {
            let last = match occs.last() {
                Some(o) => o,
                None => continue,
            };
            if !last.movable || occs.iter().filter(|o| o.unit == last.unit).count() != 1 {
                continue;
            }
            // نامی که تعریف محلی ندارد (سراسری یا گرفته‌شده در تابع بی‌نام) در سطح تابع فرض می‌شود
            let empty = vec![Vec::new()];
            let ds = self.decls.get(name).unwrap_or(&empty);
            if ds.iter().all(|d| *d == last.loops) {
                self.moves.insert(last.ptr);
            }
        }
        self.moves
    }

    fn new_unit(&mut self) {
        self.unit += 1;
    }

    fn body(&mut self, stmts: &[Stmt], is_loop: bool) {
        if is_loop {
            self.next_loop += 1;
            let id = self.next_loop;
            self.loops.push(id);
            self.stmts(stmts);
            self.loops.pop();
        } else {
            self.stmts(stmts);
        }
    }

    fn stmts(&mut self, ss: &[Stmt]) {
        for s in ss {
            self.stmt(s);
        }
    }

    fn stmt(&mut self, s: &Stmt) {
        self.new_unit();
        match s {
            Stmt::Let { name, value, .. } => {
                self.expr(value, true);
                self.decl(name);
            }
            Stmt::Assign { name, value, .. } => {
                // قاعده‌ی ۱
                let mut found = Vec::new();
                count_reads(value, name, &mut found, false);
                if found.len() == 1 && !found[0].1 {
                    self.moves.insert(found[0].0);
                }
                self.expr(value, true);
            }
            Stmt::AssignPath { target, value, .. } => {
                self.expr(value, true);
                self.expr(target, false);
            }
            Stmt::Expr(e, _) => self.expr(e, true),
            Stmt::Return(e, _) => {
                self.returns.insert(self.unit);
                if let Some(e) = e {
                    self.expr(e, true);
                }
            }
            Stmt::Break(_) | Stmt::Continue(_) => {}
            Stmt::If { branches, else_body, .. } => {
                for (c, b) in branches {
                    self.new_unit();
                    self.expr(c, true);
                    self.body(b, false);
                }
                if let Some(b) = else_body {
                    self.body(b, false);
                }
            }
            Stmt::While { cond, body, .. } => {
                self.next_loop += 1;
                let id = self.next_loop;
                self.loops.push(id);
                self.new_unit();
                self.expr(cond, true);
                self.stmts(body);
                self.loops.pop();
            }
            Stmt::For { var, start, end, body, .. } => {
                self.expr(start, true);
                self.expr(end, true);
                self.next_loop += 1;
                let id = self.next_loop;
                self.loops.push(id);
                self.decl(var);
                self.stmts(body);
                self.loops.pop();
            }
            Stmt::ForEach { var, iter, body, .. } => {
                self.expr(iter, true);
                self.next_loop += 1;
                let id = self.next_loop;
                self.loops.push(id);
                self.decl(var);
                self.stmts(body);
                self.loops.pop();
            }
            Stmt::Match { subject, arms, .. } => {
                self.expr(subject, true);
                for a in arms {
                    if let Pattern::Variant(_, bs) = &a.pat {
                        for b in bs {
                            self.decl(b);
                        }
                    }
                    self.body(&a.body, false);
                }
            }
        }
    }

    fn occ(&mut self, n: &str, ptr: usize, movable: bool) {
        let o = Occ { ptr, loops: self.loops.clone(), unit: self.unit, movable: movable && self.in_lambda == 0 };
        self.occ.entry(n.to_string()).or_default().push(o);
    }

    /// value=false: مکان (ریشه‌ی انتساب یا گیرنده‌ی متد تغییردهنده) که هرگز منتقل نمی‌شود
    fn expr(&mut self, e: &Expr, value: bool) {
        match e {
            Expr::Int(_) | Expr::Float(_) | Expr::Bool(_) | Expr::Str(_) => {}
            Expr::Var(n, _) => self.occ(n, e as *const Expr as usize, value),
            Expr::Unary(_, a, _) | Expr::Try(a, _) => self.expr(a, true),
            Expr::Binary(_, a, b, _) => {
                self.expr(a, true);
                self.expr(b, true);
            }
            Expr::Call(n, args, _) => {
                // فراخوانی متغیرِ تابع: خواندن خانه بدون انتقال
                self.occ(n, 0, false);
                for a in args {
                    self.expr(a, true);
                }
            }
            Expr::CallNamed(n, args, _) => {
                self.occ(n, 0, false);
                for a in args {
                    self.expr(&a.1, true);
                }
            }
            Expr::Array(xs, _) => {
                for x in xs {
                    self.expr(x, true);
                }
            }
            Expr::MapLit(kv, _) => {
                for (k, v) in kv {
                    self.expr(k, true);
                    self.expr(v, true);
                }
            }
            Expr::Index(a, b, _) => {
                self.expr(a, value);
                self.expr(b, true);
            }
            Expr::Field(a, _, _) => self.expr(a, value),
            Expr::Method(r, _, args, _) => {
                // گیرنده ممکن است مکان باشد (push، remove، ...): هرگز منتقل نمی‌شود
                self.expr(r, false);
                for a in args {
                    self.expr(&a.1, true);
                }
            }
            Expr::Lambda(_, body, _) => {
                self.in_lambda += 1;
                self.expr(body, true);
                self.in_lambda -= 1;
            }
        }
    }
}

/// خواندن‌های نام n در عبارت: (نشانی، درون تابع بی‌نام؟)؛ فراخوانی/مکان با نشانی ۰ (یعنی «انتقال‌ناپذیر»)
fn count_reads(e: &Expr, n: &str, out: &mut Vec<(usize, bool)>, lam: bool) {
    let sub = |x: &Expr, out: &mut Vec<(usize, bool)>| count_reads(x, n, out, lam);
    match e {
        Expr::Int(_) | Expr::Float(_) | Expr::Bool(_) | Expr::Str(_) => {}
        Expr::Var(m, _) => {
            if m == n {
                out.push((e as *const Expr as usize, lam));
            }
        }
        Expr::Unary(_, a, _) | Expr::Try(a, _) | Expr::Field(a, _, _) => sub(a, out),
        Expr::Binary(_, a, b, _) | Expr::Index(a, b, _) => {
            sub(a, out);
            sub(b, out);
        }
        Expr::Call(m, args, _) => {
            if m == n {
                out.push((0, true));
            }
            for a in args {
                sub(a, out);
            }
        }
        Expr::CallNamed(m, args, _) => {
            if m == n {
                out.push((0, true));
            }
            for a in args {
                sub(&a.1, out);
            }
        }
        Expr::Array(xs, _) => {
            for x in xs {
                sub(x, out);
            }
        }
        Expr::MapLit(kv, _) => {
            for (k, v) in kv {
                sub(k, out);
                sub(v, out);
            }
        }
        Expr::Method(r, _, args, _) => {
            // گیرنده‌ی متد ممکن است مکان باشد
            let mut tmp = Vec::new();
            count_reads(r, n, &mut tmp, lam);
            for _ in tmp {
                out.push((0, true));
            }
            for a in args {
                sub(&a.1, out);
            }
        }
        Expr::Lambda(_, body, _) => count_reads(body, n, out, true),
    }
}
