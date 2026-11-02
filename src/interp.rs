// زبان ققنوس — مجوز ققنوس (LICENSE). مفسر درختی: نوع‌های پایه و مرکب (فهرست، Map، struct، enum، match).
// مقدارهای مرکب «مقدار» هستند (کپی هنگام انتساب) و با Rc + کپی‌هنگام‌نوشتن پیاده شده‌اند (D-045).

use crate::ast::BinOp as B;
use crate::ast::*;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;


/// کلید Map (فقط نوع‌های قابل مقایسه‌ی دقیق)
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Key {
    Bool(bool),
    Int(i64),
    Str(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructVal {
    pub name: String,
    pub fields: Vec<(String, Value)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumVal {
    /// نام نوع (برای یافتن متدهای impl)
    pub ty: String,
    pub variant: String,
    pub fields: Vec<(String, Value)>,
}

/// تابع به‌عنوان مقدار: تابع نام‌دار یا تابع بی‌نام با کپی محیطش (معنای مقدار، D-045)
#[derive(Debug)]
pub enum FuncVal {
    Named(String),
    Lambda { params: Vec<String>, body: Expr, env: Vec<(String, Value)> },
}

impl PartialEq for FuncVal {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (FuncVal::Named(a), FuncVal::Named(b)) => a == b,
            _ => std::ptr::eq(self, other),
        }
    }
}

/// نشانه‌ی داخلی برگشت زودهنگام با `?` (هرگز به کاربر نمی‌رسد)
const EARLY: &str = "\u{1}qq-early-return";

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
    Unit,
    Array(Rc<Vec<Value>>),
    Map(Rc<BTreeMap<Key, Value>>),
    Struct(Rc<StructVal>),
    Enum(Rc<EnumVal>),
    Func(Rc<FuncVal>),
}
use Value as V;

fn variant(name: &str, field: Option<(&str, Value)>) -> Value {
    V::Enum(Rc::new(EnumVal {
        ty: if matches!(name, "Some" | "None") { "Option".into() } else { "Result".into() },
        variant: name.to_string(),
        fields: field.map(|(n, v)| vec![(n.to_string(), v)]).unwrap_or_default(),
    }))
}

fn key_of(v: &Value) -> Key {
    match v {
        V::Bool(b) => Key::Bool(*b),
        V::Int(i) => Key::Int(*i),
        V::Str(s) => Key::Str(s.clone()),
        _ => Key::Str(String::new()),
    }
}

fn key_value(k: &Key) -> Value {
    match k {
        Key::Bool(b) => V::Bool(*b),
        Key::Int(i) => V::Int(*i),
        Key::Str(s) => V::Str(s.clone()),
    }
}

impl Value {
    pub fn display(&self) -> String {
        match self {
            V::Int(n) => n.to_string(),
            V::Float(f) => format!("{:?}", f),
            V::Bool(b) => b.to_string(),
            V::Str(s) => s.clone(),
            V::Unit => "()".to_string(),
            _ => self.repr(),
        }
    }

    /// نمایش درون مجموعه‌ها: رشته‌ها با نقل‌قول
    fn repr(&self) -> String {
        let fields = |f: &[(String, Value)]| f.iter().map(|(n, v)| format!("{}: {}", n, v.repr())).collect::<Vec<_>>().join(", ");
        match self {
            V::Str(s) => format!("{:?}", s),
            V::Array(xs) => format!("[{}]", xs.iter().map(|x| x.repr()).collect::<Vec<_>>().join(", ")),
            V::Map(m) => format!(
                "{{{}}}",
                m.iter().map(|(k, v)| format!("{}: {}", key_value(k).repr(), v.repr())).collect::<Vec<_>>().join(", ")
            ),
            V::Struct(s) => format!("{}({})", s.name, fields(&s.fields)),
            V::Enum(e) if e.fields.is_empty() => e.variant.clone(),
            V::Enum(e) if matches!(e.variant.as_str(), "Some" | "Ok" | "Err") && e.fields.len() == 1 => {
                format!("{}({})", e.variant, e.fields[0].1.repr())
            }
            V::Func(f) => match &**f {
                FuncVal::Named(n) => format!("<fn {}>", n),
                FuncVal::Lambda { params, .. } => format!("<fn ({})>", params.join(", ")),
            },
            V::Enum(e) => format!("{}({})", e.variant, fields(&e.fields)),
            other => other.display(),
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
    fn get_mut(&mut self, name: &str) -> Option<&mut Value> {
        self.scopes.iter_mut().rev().find_map(|s| s.get_mut(name))
    }
    fn set(&mut self, name: &str, v: Value) -> bool {
        match self.get_mut(name) {
            Some(slot) => {
                *slot = v;
                true
            }
            None => false,
        }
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
                B::BitAnd => Some(x & y),
                B::BitOr => Some(x | y),
                B::BitXor => Some(x ^ y),
                B::Shl | B::Shr => {
                    if !(0..64).contains(&y) {
                        return Err(rt(line, &format!("مقدار شیفت {} بیرون از بازه‌ی 0 تا 63 است", y)));
                    }
                    Some(if op == B::Shl { x << y } else { x >> y })
                }
                B::Rem => {
                    if y == 0 {
                        return Err(rt(line, "باقی‌مانده‌ی تقسیم بر صفر"));
                    }
                    if y == -1 {
                        Some(0)
                    } else {
                        x.checked_rem(y)
                    }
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
                // باقی‌مانده با علامت مقسوم (مثل fmod در C و % در Rust)؛ تقسیم بر صفر NaN
                B::Rem => Ok(V::Float(x % y)),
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
        (V::Array(x), V::Array(y)) if op == B::Add => {
            let mut v = (*x).clone();
            v.extend(y.iter().cloned());
            Ok(V::Array(Rc::new(v)))
        }
        // برابری ساختاری برای همه‌ی نوع‌ها
        (a, b) if op == B::Eq => Ok(V::Bool(a == b)),
        (a, b) if op == B::Ne => Ok(V::Bool(a != b)),
        _ => Err(rt(line, "نوع‌های ناسازگار (خطای داخلی)")),
    }
}

/// یک گام در مسیر مقصد (`.field` یا `[index]`)
enum Seg {
    Field(String),
    Index(Value),
}

fn index_error(line: usize, i: i64, n: usize) -> String {
    rt(line, &format!("اندیس {} بیرون از محدوده است (طول {})", i, n))
}

/// رفتن به مقدار درون مسیر برای تغییر در جا
fn navigate<'v>(mut cur: &'v mut Value, segs: &[Seg], line: usize) -> Result<&'v mut Value, String> {
    for s in segs {
        cur = match (cur, s) {
            (V::Array(rc), Seg::Index(V::Int(i))) => {
                let v = Rc::make_mut(rc);
                let n = v.len();
                if *i < 0 || *i as usize >= n {
                    return Err(index_error(line, *i, n));
                }
                &mut v[*i as usize]
            }
            (V::Map(rc), Seg::Index(k)) => {
                let m = Rc::make_mut(rc);
                match m.get_mut(&key_of(k)) {
                    Some(v) => v,
                    None => return Err(rt(line, &format!("کلید {} در Map نیست", k.repr()))),
                }
            }
            (V::Struct(rc), Seg::Field(f)) => {
                let st = Rc::make_mut(rc);
                match st.fields.iter_mut().find(|(n, _)| n == f) {
                    Some((_, v)) => v,
                    None => return Err(rt(line, "متغیر تعریف نشده")),
                }
            }
            _ => return Err(rt(line, "نوع‌های ناسازگار (خطای داخلی)")),
        };
    }
    Ok(cur)
}

struct Interp<'a> {
    funcs: HashMap<&'a str, &'a Func>,
    structs: HashMap<&'a str, &'a StructDef>,
    enums: HashMap<&'a str, &'a EnumDef>,
    globals: HashMap<String, Value>,
    depth: usize,
    /// مقدار برگشت زودهنگام `?`
    early: Option<Value>,
}

pub fn run(p: &Program) -> Result<(), String> {
    let mut it = Interp {
        funcs: p.funcs.iter().map(|f| (f.name.as_str(), f)).collect(),
        structs: p.structs.iter().map(|s| (s.name.as_str(), s)).collect(),
        enums: p.enums.iter().map(|e| (e.name.as_str(), e)).collect(),
        globals: HashMap::new(),
        depth: 0,
        early: None,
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

    /// یک دور حلقه؛ Some یعنی حلقه با این Flow تمام شود
    fn loop_iter(&mut self, var: &str, v: Value, body: &[Stmt], fr: &mut Frame) -> Result<Option<Flow>, String> {
        let mut m = HashMap::new();
        m.insert(var.to_string(), v);
        fr.scopes.push(m);
        let r = self.exec_block(body, fr);
        fr.scopes.pop();
        match r? {
            Flow::Break => Ok(Some(Flow::Normal)),
            Flow::Return(v) => Ok(Some(Flow::Return(v))),
            _ => Ok(None),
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
            Stmt::AssignPath { target, value, line } => {
                let v = self.eval(value, fr)?;
                let (root, mut segs) = self.path(target, fr)?;
                let last = segs.pop();
                let slot = self.root_mut(&root, fr, *line)?;
                let parent = navigate(slot, &segs, *line)?;
                match (parent, last) {
                    (V::Array(rc), Some(Seg::Index(V::Int(i)))) => {
                        let a = Rc::make_mut(rc);
                        let n = a.len();
                        if i < 0 || i as usize >= n {
                            return Err(index_error(*line, i, n));
                        }
                        a[i as usize] = v;
                    }
                    (V::Map(rc), Some(Seg::Index(k))) => {
                        Rc::make_mut(rc).insert(key_of(&k), v);
                    }
                    (V::Struct(rc), Some(Seg::Field(f))) => {
                        if let Some((_, slot)) = Rc::make_mut(rc).fields.iter_mut().find(|(n, _)| *n == f) {
                            *slot = v;
                        }
                    }
                    _ => return Err(rt(*line, "نوع‌های ناسازگار (خطای داخلی)")),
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
                    if let Some(f) = self.loop_iter(var, V::Int(i), body, fr)? {
                        return Ok(f);
                    }
                    i += 1;
                }
                Ok(Flow::Normal)
            }
            Stmt::ForEach { var, iter, body, .. } => {
                // روی یک کپی پیمایش می‌شود؛ تغییر مجموعه درون حلقه پیمایش را خراب نمی‌کند
                let items: Vec<Value> = match self.eval(iter, fr)? {
                    V::Array(xs) => (*xs).clone(),
                    V::Map(m) => m.keys().map(key_value).collect(),
                    V::Str(s) => s.chars().map(|c| V::Str(c.to_string())).collect(),
                    _ => Vec::new(),
                };
                for v in items {
                    if let Some(f) = self.loop_iter(var, v, body, fr)? {
                        return Ok(f);
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::Match { subject, arms, .. } => {
                let v = self.eval(subject, fr)?;
                for arm in arms {
                    let binds: Option<Vec<(String, Value)>> = match (&arm.pat, &v) {
                        (Pattern::Wild, _) => Some(Vec::new()),
                        (Pattern::Int(a), V::Int(b)) if a == b => Some(Vec::new()),
                        (Pattern::Str(a), V::Str(b)) if a == b => Some(Vec::new()),
                        (Pattern::Bool(a), V::Bool(b)) if a == b => Some(Vec::new()),
                        (Pattern::Variant(name, names), V::Enum(e)) if *name == e.variant => Some(
                            names
                                .iter()
                                .zip(e.fields.iter())
                                .filter(|(n, _)| *n != "_")
                                .map(|(n, (_, val))| (n.clone(), val.clone()))
                                .collect(),
                        ),
                        _ => None,
                    };
                    if let Some(b) = binds {
                        fr.scopes.push(b.into_iter().collect());
                        let r = self.exec_block(&arm.body, fr);
                        fr.scopes.pop();
                        return r;
                    }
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

    fn root_mut<'f>(&'f mut self, root: &str, fr: &'f mut Frame, line: usize) -> Result<&'f mut Value, String> {
        if let Some(v) = fr.get_mut(root) {
            return Ok(v);
        }
        self.globals.get_mut(root).ok_or_else(|| rt(line, "متغیر تعریف نشده"))
    }

    /// مسیر یک مقصد: ریشه + گام‌ها (اندیس‌ها از قبل محاسبه می‌شوند)
    fn path(&mut self, e: &Expr, fr: &mut Frame) -> Result<(String, Vec<Seg>), String> {
        match e {
            Expr::Var(n, _) => Ok((n.clone(), Vec::new())),
            Expr::Field(b, f, _) => {
                let (r, mut s) = self.path(b, fr)?;
                s.push(Seg::Field(f.clone()));
                Ok((r, s))
            }
            Expr::Index(b, i, _) => {
                let (r, mut s) = self.path(b, fr)?;
                let iv = self.eval(i, fr)?;
                s.push(Seg::Index(iv));
                Ok((r, s))
            }
            _ => Err(rt(e.line(), "نوع‌های ناسازگار (خطای داخلی)")),
        }
    }

    fn enum_named(&self, e: &Expr, fr: &Frame) -> Option<&'a EnumDef> {
        if let Expr::Var(n, _) = e {
            if fr.get(n).is_none() && !self.globals.contains_key(n) {
                return self.enums.get(n.as_str()).copied();
            }
        }
        None
    }

    /// آرگومان‌های نام‌دار را به ترتیب پارامترها می‌چیند
    fn ordered(&mut self, names: &[String], args: &[(Option<String>, Expr)], fr: &mut Frame) -> Result<Vec<Value>, String> {
        let mut out: Vec<Option<Value>> = vec![None; names.len()];
        for (pos, (n, e)) in args.iter().enumerate() {
            let idx = match n {
                Some(n) => names.iter().position(|x| x == n).unwrap_or(pos),
                None => pos,
            };
            let v = self.eval(e, fr)?;
            if idx < out.len() {
                out[idx] = Some(v);
            }
        }
        Ok(out.into_iter().map(|v| v.unwrap_or(V::Unit)).collect())
    }

    fn eval(&mut self, e: &Expr, fr: &mut Frame) -> Result<Value, String> {
        match e {
            Expr::Int(n) => Ok(V::Int(*n)),
            Expr::Float(f) => Ok(V::Float(*f)),
            Expr::Bool(b) => Ok(V::Bool(*b)),
            Expr::Str(s) => Ok(V::Str(s.clone())),
            Expr::Var(name, line) => match fr.get(name).or_else(|| self.globals.get(name)) {
                Some(v) => Ok(v.clone()),
                None if name == "None" => Ok(variant("None", None)),
                None if self.funcs.contains_key(name.as_str()) => Ok(V::Func(Rc::new(FuncVal::Named(name.clone())))),
                None => Err(rt(*line, "متغیر تعریف نشده")),
            },
            Expr::Lambda(params, body, _) => {
                // کپی همه‌ی متغیرهای دیدنی (درونی‌ترین برنده است)
                let mut env: Vec<(String, Value)> = Vec::new();
                for sc in &fr.scopes {
                    for (k, v) in sc {
                        env.retain(|(n, _)| n != k);
                        env.push((k.clone(), v.clone()));
                    }
                }
                Ok(V::Func(Rc::new(FuncVal::Lambda {
                    params: params.iter().map(|(n, _)| n.clone()).collect(),
                    body: (**body).clone(),
                    env,
                })))
            }
            Expr::Try(inner, _) => match self.eval(inner, fr)? {
                V::Enum(e) if matches!(e.variant.as_str(), "Some" | "Ok") => Ok(e.fields[0].1.clone()),
                other => {
                    self.early = Some(other);
                    Err(EARLY.to_string())
                }
            },
            Expr::Unary(op, x, line) => {
                let v = self.eval(x, fr)?;
                match (*op, v) {
                    (UnOp::Neg, V::Int(n)) => match n.checked_neg() {
                        Some(r) => Ok(V::Int(r)),
                        None => Err(rt(*line, "سرریز عدد صحیح")),
                    },
                    (UnOp::Neg, V::Float(f)) => Ok(V::Float(-f)),
                    (UnOp::BitNot, V::Int(n)) => Ok(V::Int(!n)),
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
            Expr::Array(items, _) => {
                let mut v = Vec::with_capacity(items.len());
                for it in items {
                    v.push(self.eval(it, fr)?);
                }
                Ok(V::Array(Rc::new(v)))
            }
            Expr::MapLit(pairs, _) => {
                let mut m = BTreeMap::new();
                for (k, v) in pairs {
                    let kv = self.eval(k, fr)?;
                    let vv = self.eval(v, fr)?;
                    m.insert(key_of(&kv), vv);
                }
                Ok(V::Map(Rc::new(m)))
            }
            Expr::Index(base, idx, line) => {
                let b = self.eval(base, fr)?;
                let i = self.eval(idx, fr)?;
                match (b, i) {
                    (V::Array(xs), V::Int(i)) => {
                        if i < 0 || i as usize >= xs.len() {
                            return Err(index_error(*line, i, xs.len()));
                        }
                        Ok(xs[i as usize].clone())
                    }
                    (V::Str(s), V::Int(i)) => {
                        let n = s.chars().count();
                        if i < 0 || i as usize >= n {
                            return Err(index_error(*line, i, n));
                        }
                        Ok(V::Str(s.chars().nth(i as usize).unwrap().to_string()))
                    }
                    (V::Map(m), k) => match m.get(&key_of(&k)) {
                        Some(v) => Ok(v.clone()),
                        None => Err(rt(*line, &format!("کلید {} در Map نیست", k.repr()))),
                    },
                    _ => Err(rt(*line, "نوع‌های ناسازگار (خطای داخلی)")),
                }
            }
            Expr::Field(base, f, line) => {
                if self.enum_named(base, fr).is_some() {
                    return Ok(V::Enum(Rc::new(EnumVal { ty: self.enum_named(base, fr).map(|e| e.name.clone()).unwrap_or_default(), variant: f.clone(), fields: Vec::new() })));
                }
                match self.eval(base, fr)? {
                    V::Struct(s) => match s.fields.iter().find(|(n, _)| n == f) {
                        Some((_, v)) => Ok(v.clone()),
                        None => Err(rt(*line, "متغیر تعریف نشده")),
                    },
                    _ => Err(rt(*line, "نوع‌های ناسازگار (خطای داخلی)")),
                }
            }
            Expr::Method(base, m, args, line) => self.eval_method(base, m, args, *line, fr),
            Expr::CallNamed(name, args, line) => {
                if let Some(sd) = self.structs.get(name.as_str()).copied() {
                    let names: Vec<String> = sd.fields.iter().map(|(n, _)| n.clone()).collect();
                    let vals = self.ordered(&names, args, fr)?;
                    let fields = names.into_iter().zip(vals).collect();
                    return Ok(V::Struct(Rc::new(StructVal { name: name.clone(), fields })));
                }
                let f: &'a Func = match self.funcs.get(name.as_str()) {
                    Some(f) => f,
                    None => return Err(rt(*line, "تابع تعریف نشده")),
                };
                let names: Vec<String> = f.params.iter().map(|p| p.name.clone()).collect();
                let vals = self.ordered(&names, args, fr)?;
                self.call_user(name, vals, *line)
            }
            Expr::Call(name, args, line) => {
                let mut vals = Vec::new();
                for a in args {
                    vals.push(self.eval(a, fr)?);
                }
                if let Some(f @ V::Func(_)) = fr.get(name).or_else(|| self.globals.get(name)).cloned() {
                    return self.call_value(&f, vals, *line);
                }
                match name.as_str() {
                    "Some" | "Ok" => return Ok(variant(name, Some(("value", vals.into_iter().next().unwrap_or(V::Unit))))),
                    "Err" => return Ok(variant(name, Some(("error", vals.into_iter().next().unwrap_or(V::Unit))))),
                    _ => {}
                }
                if let Some(sd) = self.structs.get(name.as_str()).copied() {
                    let fields = sd.fields.iter().map(|(n, _)| n.clone()).zip(vals).collect();
                    return Ok(V::Struct(Rc::new(StructVal { name: name.clone(), fields })));
                }
                self.call_named(name, vals, *line)
            }
        }
    }

    fn call_named(&mut self, name: &str, vals: Vec<Value>, line: usize) -> Result<Value, String> {
        match name {
            "print" => {
                let parts: Vec<String> = vals.iter().map(|v| v.display()).collect();
                println!("{}", parts.join(" "));
                Ok(V::Unit)
            }
            "len" => match &vals[0] {
                V::Str(s) => Ok(V::Int(s.chars().count() as i64)),
                V::Array(xs) => Ok(V::Int(xs.len() as i64)),
                V::Map(m) => Ok(V::Int(m.len() as i64)),
                _ => Err(rt(line, "len فقط روی Str")),
            },
            "str" => Ok(V::Str(vals[0].display())),
            "int" => match &vals[0] {
                V::Int(n) => Ok(V::Int(*n)),
                V::Float(f) => Ok(V::Int(*f as i64)),
                V::Bool(b) => Ok(V::Int(if *b { 1 } else { 0 })),
                V::Str(s) => match s.trim().parse::<i64>() {
                    Ok(n) => Ok(V::Int(n)),
                    Err(_) => Err(rt(line, "رشته را نمی‌توان به Int تبدیل کرد")),
                },
                _ => Err(rt(line, "تبدیل نامعتبر")),
            },
            "float" => match &vals[0] {
                V::Int(n) => Ok(V::Float(*n as f64)),
                V::Float(f) => Ok(V::Float(*f)),
                V::Str(s) => match s.trim().parse::<f64>() {
                    Ok(f) => Ok(V::Float(f)),
                    Err(_) => Err(rt(line, "رشته را نمی‌توان به Float تبدیل کرد")),
                },
                _ => Err(rt(line, "تبدیل نامعتبر")),
            },
            _ => match crate::builtins::find(name) {
                Some(sig) => crate::builtins::call(sig, vals).map_err(|e| rt(line, &e)),
                None => self.call_user(name, vals, line),
            },
        }
    }

    fn eval_method(
        &mut self,
        base: &Expr,
        m: &str,
        args: &[(Option<String>, Expr)],
        line: usize,
        fr: &mut Frame,
    ) -> Result<Value, String> {
        // Shape.Circle(r: 2.0)
        if let Some(ed) = self.enum_named(base, fr) {
            let names: Vec<String> = ed
                .variants
                .iter()
                .find(|(n, _)| n == m)
                .map(|(_, f)| f.iter().map(|(n, _)| n.clone()).collect())
                .unwrap_or_default();
            let vals = self.ordered(&names, args, fr)?;
            let fields = names.into_iter().zip(vals).collect();
            return Ok(V::Enum(Rc::new(EnumVal { ty: ed.name.clone(), variant: m.to_string(), fields })));
        }
        let mut vals = Vec::new();
        for (_, a) in args {
            vals.push(self.eval(a, fr)?);
        }
        let recv = self.eval(base, fr)?;
        // متدهای تغییردهنده‌ی فهرست و Map: در جا روی متغیر
        if matches!(m, "push" | "pop" | "insert" | "remove_at" | "clear" | "remove") && matches!(recv, V::Array(_) | V::Map(_)) {
            drop(recv);
            let (root, segs) = self.path(base, fr)?;
            let slot = self.root_mut(&root, fr, line)?;
            let target = navigate(slot, &segs, line)?;
            return mutate(target, m, vals, line);
        }
        if let V::Array(xs) = &recv {
            if is_array_query(m) {
                return Ok(array_query(xs, m, &vals));
            }
        }
        if let V::Array(xs) = &recv {
            if matches!(m, "map" | "filter" | "any" | "all" | "find" | "reduce") {
                let xs = xs.clone();
                return self.higher_order(&xs, m, vals, line);
            }
        }
        if let V::Enum(e) = &recv {
            if matches!(e.variant.as_str(), "Some" | "None" | "Ok" | "Err") {
                let good = matches!(e.variant.as_str(), "Some" | "Ok");
                match m {
                    "is_some" | "is_ok" => return Ok(V::Bool(good)),
                    "is_none" | "is_err" => return Ok(V::Bool(!good)),
                    "unwrap_or" => return Ok(if good { e.fields[0].1.clone() } else { vals[0].clone() }),
                    "unwrap" => {
                        return if good {
                            Ok(e.fields[0].1.clone())
                        } else if e.variant == "None" {
                            Err(rt(line, "unwrap روی None ممکن نیست"))
                        } else {
                            Err(rt(line, &format!("unwrap روی Err: {}", e.fields[0].1.display())))
                        };
                    }
                    _ => {}
                }
            }
        }
        if let V::Map(map) = &recv {
            if is_map_query(m) {
                return Ok(match m {
                    "len" => V::Int(map.len() as i64),
                    "has" => V::Bool(map.contains_key(&key_of(&vals[0]))),
                    "get" => map.get(&key_of(&vals[0])).cloned().unwrap_or_else(|| vals[1].clone()),
                    "keys" => V::Array(Rc::new(map.keys().map(key_value).collect())),
                    _ => V::Array(Rc::new(map.values().cloned().collect())),
                });
            }
        }
        // متد impl بر اساس نوع واقعی مقدار (توزیع پویا برای T: Trait هم همین است)
        let key = format!("{}.{}", value_key(&recv), m);
        if self.funcs.contains_key(key.as_str()) {
            let mut all = vec![recv];
            all.extend(vals);
            return self.call_user(&key, all, line);
        }
        // فراخوانی یکسان: x.f(a) همان f(x, a) است
        let mut all = vec![recv];
        all.extend(vals);
        self.call_named(m, all, line)
    }

    fn call_user(&mut self, name: &str, vals: Vec<Value>, line: usize) -> Result<Value, String> {
        let f: &'a Func = match self.funcs.get(name) {
            Some(f) => f,
            None => return Err(rt(line, "تابع تعریف نشده")),
        };
        if self.depth >= crate::builtins::RECURSION_LIMIT.with(|l| l.get()) {
            return Err(rt(line, "عمق بازگشت بیش از حد مجاز است (سرریز پشته)"));
        }
        self.depth += 1;
        let mut frame = Frame::new();
        for (p, v) in f.params.iter().zip(vals) {
            frame.declare(p.name.clone(), v);
        }
        let r = self.exec_stmts(&f.body, &mut frame);
        self.depth -= 1;
        match r {
            Ok(Flow::Return(v)) => Ok(v),
            Ok(_) => Ok(V::Unit),
            // ? در همین تابع: مقدار None/Err برگردانده می‌شود
            Err(e) if e == EARLY => Ok(self.early.take().unwrap_or(V::Unit)),
            Err(e) => Err(e),
        }
    }

    /// فراخوانی مقدار تابعی (تابع نام‌دار یا بی‌نام)
    fn call_value(&mut self, f: &Value, args: Vec<Value>, line: usize) -> Result<Value, String> {
        let V::Func(fv) = f else { return Err(rt(line, "نوع‌های ناسازگار (خطای داخلی)")) };
        match &**fv {
            FuncVal::Named(n) => self.call_user(n, args, line),
            FuncVal::Lambda { params, body, env } => {
                if self.depth >= crate::builtins::RECURSION_LIMIT.with(|l| l.get()) {
                    return Err(rt(line, "عمق بازگشت بیش از حد مجاز است (سرریز پشته)"));
                }
                self.depth += 1;
                let mut frame = Frame::new();
                for (n, v) in env {
                    frame.declare(n.clone(), v.clone());
                }
                for (p, v) in params.iter().zip(args) {
                    frame.declare(p.clone(), v);
                }
                let fv2 = fv.clone();
                let FuncVal::Lambda { body: b, .. } = &*fv2 else { unreachable!() };
                let _ = body;
                let r = self.eval(b, &mut frame);
                self.depth -= 1;
                r
            }
        }
    }

    fn higher_order(&mut self, xs: &[Value], m: &str, vals: Vec<Value>, line: usize) -> Result<Value, String> {
        let mut it = vals.into_iter();
        if m == "reduce" {
            let mut acc = it.next().unwrap_or(V::Unit);
            let f = it.next().unwrap_or(V::Unit);
            for x in xs {
                acc = self.call_value(&f, vec![acc, x.clone()], line)?;
            }
            return Ok(acc);
        }
        let f = it.next().unwrap_or(V::Unit);
        let mut out = Vec::new();
        for x in xs {
            let r = self.call_value(&f, vec![x.clone()], line)?;
            match m {
                "map" => out.push(r),
                "filter" => {
                    if r == V::Bool(true) {
                        out.push(x.clone());
                    }
                }
                "any" if r == V::Bool(true) => return Ok(V::Bool(true)),
                "all" if r == V::Bool(false) => return Ok(V::Bool(false)),
                "find" if r == V::Bool(true) => return Ok(variant("Some", Some(("value", x.clone())))),
                _ => {}
            }
        }
        Ok(match m {
            "any" => V::Bool(false),
            "all" => V::Bool(true),
            "find" => variant("None", None),
            _ => V::Array(Rc::new(out)),
        })
    }
}

fn is_array_query(m: &str) -> bool {
    matches!(m, "len" | "contains" | "index_of" | "reversed" | "sorted" | "slice" | "join")
}

fn is_map_query(m: &str) -> bool {
    matches!(m, "len" | "has" | "get" | "keys" | "values")
}

fn array_query(xs: &[Value], m: &str, vals: &[Value]) -> Value {
    match m {
        "len" => V::Int(xs.len() as i64),
        "contains" => V::Bool(xs.contains(&vals[0])),
        "index_of" => V::Int(xs.iter().position(|x| *x == vals[0]).map(|i| i as i64).unwrap_or(-1)),
        "reversed" => V::Array(Rc::new(xs.iter().rev().cloned().collect())),
        "sorted" => {
            let mut v = xs.to_vec();
            v.sort_by(|a, b| match (a, b) {
                (V::Int(x), V::Int(y)) => x.cmp(y),
                (V::Float(x), V::Float(y)) => x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal),
                (V::Str(x), V::Str(y)) => x.cmp(y),
                _ => std::cmp::Ordering::Equal,
            });
            V::Array(Rc::new(v))
        }
        "slice" => {
            let n = xs.len() as i64;
            let (a, b) = match (&vals[0], &vals[1]) {
                (V::Int(a), V::Int(b)) => ((*a).clamp(0, n) as usize, (*b).clamp(0, n) as usize),
                _ => (0, 0),
            };
            V::Array(Rc::new(if a < b { xs[a..b].to_vec() } else { Vec::new() }))
        }
        _ => {
            let sep = match &vals[0] {
                V::Str(s) => s.clone(),
                _ => String::new(),
            };
            V::Str(xs.iter().map(|x| x.display()).collect::<Vec<_>>().join(&sep))
        }
    }
}

/// متدهای تغییردهنده روی مقداری که در جا قرار دارد
fn mutate(target: &mut Value, m: &str, vals: Vec<Value>, line: usize) -> Result<Value, String> {
    match target {
        V::Array(rc) => {
            let a = Rc::make_mut(rc);
            match m {
                "push" => {
                    a.push(vals.into_iter().next().unwrap_or(V::Unit));
                    Ok(V::Unit)
                }
                "pop" => a.pop().ok_or_else(|| rt(line, "pop روی فهرست خالی ممکن نیست")),
                "insert" => {
                    let mut it = vals.into_iter();
                    let (Some(V::Int(i)), Some(v)) = (it.next(), it.next()) else { return Ok(V::Unit) };
                    let n = a.len();
                    if i < 0 || i as usize > n {
                        return Err(index_error(line, i, n));
                    }
                    a.insert(i as usize, v);
                    Ok(V::Unit)
                }
                "remove_at" => {
                    let Some(V::Int(i)) = vals.into_iter().next() else { return Ok(V::Unit) };
                    let n = a.len();
                    if i < 0 || i as usize >= n {
                        return Err(index_error(line, i, n));
                    }
                    Ok(a.remove(i as usize))
                }
                _ => {
                    a.clear();
                    Ok(V::Unit)
                }
            }
        }
        V::Map(rc) => {
            let map = Rc::make_mut(rc);
            match m {
                "remove" => {
                    if let Some(k) = vals.first() {
                        map.remove(&key_of(k));
                    }
                }
                _ => map.clear(),
            }
            Ok(V::Unit)
        }
        _ => Err(rt(line, "نوع‌های ناسازگار (خطای داخلی)")),
    }
}

/// کلید نوع یک مقدار برای یافتن متد impl
fn value_key(v: &Value) -> String {
    match v {
        V::Int(_) => "Int".into(),
        V::Float(_) => "Float".into(),
        V::Bool(_) => "Bool".into(),
        V::Str(_) => "Str".into(),
        V::Unit => "Unit".into(),
        V::Array(_) => "Array".into(),
        V::Map(_) => "Map".into(),
        V::Struct(s) => s.name.clone(),
        V::Enum(e) => e.ty.clone(),
        V::Func(_) => "Fn".into(),
    }
}
