#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Int,
    Float,
    Bool,
    Str,
    Unit,
    /// فهرست `[T]`
    Array(Box<Type>),
    /// نگاشت `Map[K, V]`
    Map(Box<Type>, Box<Type>),
    /// نوع نام‌دار: struct یا enum (در بررسی نوع حل می‌شود)
    Named(String),
    /// مقدار شاید-نبود: `Option[T]` با حالت‌های Some و None
    Option(Box<Type>),
    /// نتیجه یا خطا: `Result[T, E]` با حالت‌های Ok و Err
    Result(Box<Type>, Box<Type>),
    /// تابع به‌عنوان مقدار: `Fn(Int, Int) -> Int`
    Func(Vec<Type>, Box<Type>),
    /// پارامتر نوع درون تابع یا ساختار generic (`T`)
    Param(String),
    /// ساختار generic با آرگومان نوع: `Pair[Int, Str]`
    App(String, Vec<Type>),
}

impl Type {
    pub fn name(&self) -> String {
        match self {
            Type::Int => "Int".into(),
            Type::Float => "Float".into(),
            Type::Bool => "Bool".into(),
            Type::Str => "Str".into(),
            Type::Unit => "Unit".into(),
            Type::Array(t) => format!("[{}]", t.name()),
            Type::Map(k, v) => format!("Map[{}, {}]", k.name(), v.name()),
            Type::Named(n) => n.clone(),
            Type::Option(t) => format!("Option[{}]", t.name()),
            Type::Result(t, e) => format!("Result[{}, {}]", t.name(), e.name()),
            Type::Param(n) => n.clone(),
            Type::App(n, args) => format!("{}[{}]", n, args.iter().map(|a| a.name()).collect::<Vec<_>>().join(", ")),
            Type::Func(ps, r) => format!(
                "Fn({}) -> {}",
                ps.iter().map(|p| p.name()).collect::<Vec<_>>().join(", "),
                r.name()
            ),
        }
    }

    pub fn from_name(s: &str) -> Option<Type> {
        match s {
            "Int" => Some(Type::Int),
            "Float" => Some(Type::Float),
            "Bool" => Some(Type::Bool),
            "Str" => Some(Type::Str),
            "Unit" => Some(Type::Unit),
            _ => None,
        }
    }

    pub fn is_primitive(&self) -> bool {
        matches!(self, Type::Int | Type::Float | Type::Bool | Type::Str | Type::Unit)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
    Var(String, usize),
    Unary(UnOp, Box<Expr>, usize),
    Binary(BinOp, Box<Expr>, Box<Expr>, usize),
    Call(String, Vec<Expr>, usize),
    /// فراخوانی با آرگومان نام‌دار: `Point(x: 1, y: 2)`
    CallNamed(String, Vec<(Option<String>, Expr)>, usize),
    /// `[a, b, c]`
    Array(Vec<Expr>, usize),
    /// `{k: v, ...}`
    MapLit(Vec<(Expr, Expr)>, usize),
    /// `xs[i]`
    Index(Box<Expr>, Box<Expr>, usize),
    /// `p.x` یا `Shape.Empty`
    Field(Box<Expr>, String, usize),
    /// `xs.push(1)`، `p.area()`، `Shape.Circle(r: 2.0)`
    Method(Box<Expr>, String, Vec<(Option<String>, Expr)>, usize),
    /// تابع بی‌نام: `(x: Int) => x * 2` (نوع پارامتر اگر از بافت معلوم باشد اختیاری است)
    Lambda(Vec<(String, Option<Type>)>, Box<Expr>, usize),
    /// پخش خطا: `value?`
    Try(Box<Expr>, usize),
}

impl Expr {
    pub fn line(&self) -> usize {
        match self {
            Expr::Int(_) | Expr::Float(_) | Expr::Bool(_) | Expr::Str(_) => 0,
            Expr::Var(_, l)
            | Expr::Unary(_, _, l)
            | Expr::Binary(_, _, _, l)
            | Expr::Call(_, _, l)
            | Expr::CallNamed(_, _, l)
            | Expr::Array(_, l)
            | Expr::MapLit(_, l)
            | Expr::Index(_, _, l)
            | Expr::Field(_, _, l)
            | Expr::Method(_, _, _, l)
            | Expr::Lambda(_, _, l)
            | Expr::Try(_, l) => *l,
        }
    }
}

/// الگوی شاخه‌ی match
#[derive(Debug, Clone)]
pub enum Pattern {
    Wild,
    Int(i64),
    Str(String),
    Bool(bool),
    /// حالت enum با نام متغیرهای داده (`Circle(r)`)
    Variant(String, Vec<String>),
}

#[derive(Debug, Clone)]
pub struct Arm {
    pub pat: Pattern,
    pub body: Vec<Stmt>,
    pub line: usize,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Stmt {
    Let {
        name: String,
        mutable: bool,
        ty: Option<Type>,
        value: Expr,
        line: usize,
    },
    Assign {
        name: String,
        value: Expr,
        line: usize,
    },
    /// انتساب به فیلد یا عضو: `p.x = 1`، `xs[i] = 2`، `m["k"] = 3`
    AssignPath {
        target: Expr,
        value: Expr,
        line: usize,
    },
    /// `for x in xs:` (فهرست، کلیدهای Map، نویسه‌های Str)
    ForEach {
        var: String,
        iter: Expr,
        body: Vec<Stmt>,
        line: usize,
    },
    Match {
        subject: Expr,
        arms: Vec<Arm>,
        line: usize,
    },
    Expr(Expr, usize),
    If {
        branches: Vec<(Expr, Vec<Stmt>)>,
        else_body: Option<Vec<Stmt>>,
        line: usize,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
        line: usize,
    },
    For {
        var: String,
        start: Expr,
        end: Expr,
        body: Vec<Stmt>,
        line: usize,
    },
    Return(Option<Expr>, usize),
    Break(usize),
    Continue(usize),
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub ty: Type,
}

#[derive(Debug, Clone)]
pub struct Func {
    pub name: String,
    /// پارامترهای نوع با محدودیت‌هایشان: `[T: Shape + Show]`
    pub type_params: Vec<(String, Vec<String>)>,
    pub params: Vec<Param>,
    pub ret: Type,
    pub body: Vec<Stmt>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct Global {
    pub name: String,
    pub ty: Option<Type>,
    pub value: Expr,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct StructDef {
    pub name: String,
    pub type_params: Vec<String>,
    pub fields: Vec<(String, Type)>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct EnumDef {
    pub name: String,
    /// حالت‌ها با فیلدهای داده‌شان
    pub variants: Vec<(String, Vec<(String, Type)>)>,
    pub line: usize,
}

/// `trait Name:` با امضای متدها (بدون self): (نام، پارامترها، خروجی)
#[derive(Debug, Clone)]
pub struct TraitDef {
    pub name: String,
    pub methods: Vec<(String, Vec<Type>, Type)>,
    pub line: usize,
}

/// `impl [Trait for] Type:`؛ متدها به‌صورت تابع «Type.method» با پارامتر اول self در funcs هستند
#[derive(Debug, Clone)]
pub struct ImplDef {
    pub trait_name: Option<String>,
    pub target: Type,
    #[allow(dead_code)]
    pub methods: Vec<String>,
    pub line: usize,
}

/// کلید نوع برای یافتن متدهای impl (`Circle`، `Int`، ...)
pub fn type_key(t: &Type) -> String {
    match t {
        Type::App(n, _) => n.clone(),
        other => other.name(),
    }
}

#[derive(Debug, Clone)]
pub struct Program {
    pub traits: Vec<TraitDef>,
    pub impls: Vec<ImplDef>,
    /// `import a.b` -> (["a", "b"], خط)
    pub imports: Vec<(Vec<String>, usize)>,
    pub structs: Vec<StructDef>,
    pub enums: Vec<EnumDef>,
    pub globals: Vec<Global>,
    pub funcs: Vec<Func>,
    pub main: Vec<Stmt>,
}
