use crate::ast::BinOp as B;
use crate::ast::*;
use std::collections::HashMap;

const MAX_DEPTH: usize = 20_000;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
    Unit,
}
use Value as V;

impl Value {
    fn display(&self) -> String {
        match self {
            V::Int(n) => n.to_string(),
            V::Float(f) => format!("{:?}", f),
            V::Bool(b) => b.to_string(),
            V::Str(s) => s.clone(),
            V::Unit => "()".to_string(),
        }
    }
}

enum Flow {
    Normal,
    Break,
    Continue,
    Return(Value),
}

struct Frame {
    scopes: Vec<HashMap<String, Value>>,
}

impl Frame {
    fn new() -> Self {
        Frame { scopes: vec![HashMap::new()] }
    }
    fn get(&self, name: &str) -> Option<&Value> {
        self.scopes.iter().rev().find_map(|s| s.get(name))
    }
    fn set(&mut self, name: &str, v: Value) -> bool {
        for s in self.scopes.iter_mut().rev() {
            if let Some(slot) = s.get_mut(name) {
                *slot = v;
                return true;
            }
        }
        false
    }
    fn declare(&mut self, name: String, v: Value) {
        self.scopes.last_mut().unwrap().insert(name, v);
    }
}

fn rt(line: usize, msg: &str) -> String {
    format!("خطای زمان اجرا [خط {}]: {}", line, msg)
}

fn cmp_op<T: PartialOrd>(op: BinOp, x: &T, y: &T) -> Option<bool> {
    match op {
        B::Eq => Some(x == y),
        B::Ne => Some(x != y),
        B::Lt => Some(x < y),
        B::Le => Some(x <= y),
        B::Gt => Some(x > y),
        B::Ge => Some(x >= y),
        _ => None,
    }
}

fn binop(op: BinOp, a: Value, b: Value, line: usize) -> Result<Value, String> {
    match (a, b) {
        (V::Int(x), V::Int(y)) => {
            if let Some(r) = cmp_op(op, &x, &y) {
                return Ok(V::Bool(r));
            }
            let res = match op {
                B::Add => x.checked_add(y),
                B::Sub => x.checked_sub(y),
                B::Mul => x.checked_mul(y),
                B::Div => {
                    if y == 0 {
                        return Err(rt(line, "تقسیم بر صفر"));
                    }
                    x.checked_div(y)
                }
                B::Rem => {
                    if y == 0 {
                        return Err(rt(line, "باقی‌مانده‌ی تقسیم بر صفر"));
                    }
                    if y == -1 { Some(0) } else { x.checked_rem(y) }
                }
                _ => return Err(rt(line, "عملگر نامعتبر (خطای داخلی)")),
            };
            match res {
                Some(v) => Ok(V::Int(v)),
                None => Err(rt(line, "سرریز عدد صحیح")),
            }
        }
        (V::Float(x), V::Float(y)) => {
            if let Some(r) = cmp_op(op, &x, &y) {
                return Ok(V::Bool(r));
            }
            match op {
                B::Add => Ok(V::Float(x + y)),
                B::Sub => Ok(V::Float(x - y)),
                B::Mul => Ok(V::Float(x * y)),
                B::Div => Ok(V::Float(x / y)),
                _ => Err(rt(line, "عملگر نامعتبر (خطای داخلی)")),
            }
        }
        (V::Str(x), V::Str(y)) => {
            if let Some(r) = cmp_op(op, &x, &y) {
                return Ok(V::Bool(r));
            }
            match op {
                B::Add => Ok(V::Str(x + &y)),
                _ => Err(rt(line, "عملگر نامعتبر (خطای داخلی)")),
            }
        }
        (V::Bool(x), V::Bool(y)) => match cmp_op(op, &x, &y) {
            Some(r) if matches!(op, B::Eq | B::Ne) => Ok(V::Bool(r)),
            _ => Err(rt(line, "عملگر نامعتبر (خطای داخلی)")),
        },
        _ => Err(rt(line, "نوع‌های ناسازگار (خطای داخلی)")),
    }
}

struct Interp<'a> {
    funcs: HashMap<&'a str, &'a Func>,
    globals: HashMap<String, Value>,
    depth: usize,
}

pub fn run(p: &Program) -> Result<(), String> {
    let mut it = Interp {
        funcs: p.funcs.iter().map(|f| (f.name.as_str(), f)).collect(),
        depth: 0,
        globals: HashMap::new(),
    };
    for g in &p.globals {
        let mut fr = Frame::new();
        let v = it.eval(&g.value, &mut fr)?;
        it.globals.insert(g.name.clone(), v);
    }
    let mut frame = Frame::new();
    it.exec_stmts(&p.main, &mut frame)?;
    Ok(())
}

impl<'a> Interp<'a> {
    fn exec_stmts(&mut self, stmts: &[Stmt], fr: &mut Frame) -> Result<Flow, String> {
        for s in stmts {
            match self.exec(s, fr)? {
                Flow::Normal => {}
                other => return Ok(other),
            }
        }
        Ok(Flow::Normal)
    }

    fn exec_block(&mut self, stmts: &[Stmt], fr: &mut Frame) -> Result<Flow, String> {
        fr.scopes.push(HashMap::new());
        let r = self.exec_stmts(stmts, fr);
        fr.scopes.pop();
        r
    }

    fn eval_bool(&mut self, e: &Expr, fr: &mut Frame) -> Result<bool, String> {
        match self.eval(e, fr)? {
            V::Bool(b) => Ok(b),
            _ => Err("خطای داخلی: انتظار Bool".to_string()),
        }
    }

    fn eval_int(&mut self, e: &Expr, fr: &mut Frame) -> Result<i64, String> {
        match self.eval(e, fr)? {
            V::Int(n) => Ok(n),
            _ => Err("خطای داخلی: انتظار Int".to_string()),
        }
    }

    fn exec(&mut self, s: &Stmt, fr: &mut Frame) -> Result<Flow, String> {
        match s {
            Stmt::Let { name, value, .. } => {
                let v = self.eval(value, fr)?;
                fr.declare(name.clone(), v);
                Ok(Flow::Normal)
            }
            Stmt::Assign { name, value, line } => {
                let v = self.eval(value, fr)?;
                if !fr.set(name, v.clone()) {
                    match self.globals.get_mut(name) {
                        Some(slot) => *slot = v,
                        None => return Err(rt(*line, "متغیر تعریف نشده")),
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::Expr(e, _) => {
                self.eval(e, fr)?;
                Ok(Flow::Normal)
            }
            Stmt::If { branches, else_body, .. } => {
                for (c, b) in branches {
                    if self.eval_bool(c, fr)? {
                        return self.exec_block(b, fr);
                    }
                }
                if let Some(b) = else_body {
                    return self.exec_block(b, fr);
                }
                Ok(Flow::Normal)
            }
            Stmt::While { cond, body, .. } => {
                loop {
                    if !self.eval_bool(cond, fr)? {
                        break;
                    }
                    match self.exec_block(body, fr)? {
                        Flow::Break => break,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        _ => {}
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::For { var, start, end, body, .. } => {
                let s = self.eval_int(start, fr)?;
                let e = self.eval_int(end, fr)?;
                let mut i = s;
                while i < e {
                    let mut m = HashMap::new();
                    m.insert(var.clone(), V::Int(i));
                    fr.scopes.push(m);
                    let r = self.exec_block(body, fr);
                    fr.scopes.pop();
                    match r? {
                        Flow::Break => break,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        _ => {}
                    }
                    i += 1;
                }
                Ok(Flow::Normal)
            }
            Stmt::Return(e, _) => {
                let v = match e {
                    Some(x) => self.eval(x, fr)?,
                    None => V::Unit,
                };
                Ok(Flow::Return(v))
            }
            Stmt::Break(_) => Ok(Flow::Break),
            Stmt::Continue(_) => Ok(Flow::Continue),
        }
    }

    fn eval(&mut self, e: &Expr, fr: &mut Frame) -> Result<Value, String> {
        match e {
            Expr::Int(n) => Ok(V::Int(*n)),
            Expr::Float(f) => Ok(V::Float(*f)),
            Expr::Bool(b) => Ok(V::Bool(*b)),
            Expr::Str(s) => Ok(V::Str(s.clone())),
            Expr::Var(name, line) => match fr.get(name).or_else(|| self.globals.get(name)) {
                Some(v) => Ok(v.clone()),
                None => Err(rt(*line, "متغیر تعریف نشده")),
            },
            Expr::Unary(op, x, line) => {
                let v = self.eval(x, fr)?;
                match (*op, v) {
                    (UnOp::Neg, V::Int(n)) => match n.checked_neg() {
                        Some(r) => Ok(V::Int(r)),
                        None => Err(rt(*line, "سرریز عدد صحیح")),
                    },
                    (UnOp::Neg, V::Float(f)) => Ok(V::Float(-f)),
                    (UnOp::Not, V::Bool(b)) => Ok(V::Bool(!b)),
                    _ => Err(rt(*line, "عملگر یکانی نامعتبر (خطای داخلی)")),
                }
            }
            Expr::Binary(op, l, r, line) => {
                if *op == B::And {
                    if !self.eval_bool(l, fr)? {
                        return Ok(V::Bool(false));
                    }
                    return Ok(V::Bool(self.eval_bool(r, fr)?));
                }
                if *op == B::Or {
                    if self.eval_bool(l, fr)? {
                        return Ok(V::Bool(true));
                    }
                    return Ok(V::Bool(self.eval_bool(r, fr)?));
                }
                let a = self.eval(l, fr)?;
                let b = self.eval(r, fr)?;
                binop(*op, a, b, *line)
            }
            Expr::Call(name, args, line) => {
                let mut vals = Vec::new();
                for a in args {
                    vals.push(self.eval(a, fr)?);
                }
                match name.as_str() {
                    "print" => {
                        let parts: Vec<String> = vals.iter().map(|v| v.display()).collect();
                        println!("{}", parts.join(" "));
                        Ok(V::Unit)
                    }
                    "len" => match &vals[0] {
                        V::Str(s) => Ok(V::Int(s.chars().count() as i64)),
                        _ => Err(rt(*line, "len فقط روی Str")),
                    },
                    "str" => Ok(V::Str(vals[0].display())),
                    "int" => match &vals[0] {
                        V::Int(n) => Ok(V::Int(*n)),
                        V::Float(f) => Ok(V::Int(*f as i64)),
                        V::Bool(b) => Ok(V::Int(if *b { 1 } else { 0 })),
                        V::Str(s) => match s.trim().parse::<i64>() {
                            Ok(n) => Ok(V::Int(n)),
                            Err(_) => Err(rt(*line, "رشته را نمی‌توان به Int تبدیل کرد")),
                        },
                        _ => Err(rt(*line, "تبدیل نامعتبر")),
                    },
                    "float" => match &vals[0] {
                        V::Int(n) => Ok(V::Float(*n as f64)),
                        V::Float(f) => Ok(V::Float(*f)),
                        V::Str(s) => match s.trim().parse::<f64>() {
                            Ok(f) => Ok(V::Float(f)),
                            Err(_) => Err(rt(*line, "رشته را نمی‌توان به Float تبدیل کرد")),
                        },
                        _ => Err(rt(*line, "تبدیل نامعتبر")),
                    },
                    _ => match crate::builtins::find(name) {
                        Some(sig) => crate::builtins::call(sig, vals).map_err(|e| rt(*line, &e)),
                        None => self.call_user(name, vals, *line),
                    },
                }
            }
        }
    }

    fn call_user(&mut self, name: &str, vals: Vec<Value>, line: usize) -> Result<Value, String> {
        let f: &'a Func = match self.funcs.get(name) {
            Some(f) => *f,
            None => return Err(rt(line, "تابع تعریف نشده")),
        };
        if self.depth >= MAX_DEPTH {
            return Err(rt(line, "عمق بازگشت بیش از حد مجاز است (سرریز پشته)"));
        }
        self.depth += 1;
        let mut frame = Frame::new();
        for (p, v) in f.params.iter().zip(vals.into_iter()) {
            frame.declare(p.name.clone(), v);
        }
        let r = self.exec_stmts(&f.body, &mut frame);
        self.depth -= 1;
        match r? {
            Flow::Return(v) => Ok(v),
            _ => Ok(V::Unit),
        }
    }
}
