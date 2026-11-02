use crate::ast::*;
use crate::lexer::{Tok, Token};

type PResult<T> = Result<T, String>;

pub struct Parser {
    toks: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(toks: Vec<Token>) -> Self {
        Parser { toks, pos: 0 }
    }

    fn peek(&self) -> &Tok {
        &self.toks[self.pos].tok
    }

    fn peek_at(&self, n: usize) -> &Tok {
        let i = (self.pos + n).min(self.toks.len() - 1);
        &self.toks[i].tok
    }

    fn line(&self) -> usize {
        self.toks[self.pos].line
    }

    fn advance(&mut self) -> Tok {
        let t = self.toks[self.pos].tok.clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }

    fn fail<T>(&self, msg: String) -> PResult<T> {
        Err(format!("خطا [خط {}]: {}", self.line(), msg))
    }

    fn expect(&mut self, t: Tok, what: &str) -> PResult<()> {
        if *self.peek() == t {
            self.advance();
            Ok(())
        } else {
            let got = format!("{:?}", self.peek());
            self.fail(format!("انتظار {} بود ولی {} دیده شد", what, got))
        }
    }

    fn end_stmt(&mut self) -> PResult<()> {
        self.expect(Tok::Newline, "پایان خط")
    }

    fn ident(&mut self, what: &str) -> PResult<String> {
        if let Tok::Ident(s) = self.peek().clone() {
            self.advance();
            Ok(s)
        } else {
            let got = format!("{:?}", self.peek());
            self.fail(format!("انتظار {} بود ولی {} دیده شد", what, got))
        }
    }

    /// `Int`، `[T]`، `Map[K, V]` یا نام struct/enum
    fn parse_type(&mut self) -> PResult<Type> {
        if *self.peek() == Tok::LBracket {
            self.advance();
            let inner = self.parse_type()?;
            self.expect(Tok::RBracket, "']'")?;
            return Ok(Type::Array(Box::new(inner)));
        }
        let name = self.ident("نام نوع")?;
        if name == "Option" && *self.peek() == Tok::LBracket {
            self.advance();
            let t = self.parse_type()?;
            self.expect(Tok::RBracket, "']'")?;
            return Ok(Type::Option(Box::new(t)));
        }
        if name == "Result" && *self.peek() == Tok::LBracket {
            self.advance();
            let t = self.parse_type()?;
            self.expect(Tok::Comma, "','")?;
            let e = self.parse_type()?;
            self.expect(Tok::RBracket, "']'")?;
            return Ok(Type::Result(Box::new(t), Box::new(e)));
        }
        if name == "Fn" && *self.peek() == Tok::LParen {
            self.advance();
            let mut ps = Vec::new();
            if *self.peek() != Tok::RParen {
                loop {
                    ps.push(self.parse_type()?);
                    if *self.peek() == Tok::Comma {
                        self.advance();
                    } else {
                        break;
                    }
                }
            }
            self.expect(Tok::RParen, "')'")?;
            self.expect(Tok::Arrow, "'->'")?;
            let r = self.parse_type()?;
            return Ok(Type::Func(ps, Box::new(r)));
        }
        if name != "Map" && *self.peek() == Tok::LBracket {
            // Pair[Int, Str]
            self.advance();
            let mut args = vec![self.parse_type()?];
            while *self.peek() == Tok::Comma {
                self.advance();
                args.push(self.parse_type()?);
            }
            self.expect(Tok::RBracket, "']'")?;
            return Ok(Type::App(name, args));
        }
        if name == "Map" && *self.peek() == Tok::LBracket {
            self.advance();
            let k = self.parse_type()?;
            self.expect(Tok::Comma, "','")?;
            let v = self.parse_type()?;
            self.expect(Tok::RBracket, "']'")?;
            return Ok(Type::Map(Box::new(k), Box::new(v)));
        }
        Ok(Type::from_name(&name).unwrap_or(Type::Named(name)))
    }

    /// فهرست «نام: نوع» درون پرانتز (برای حالت‌های enum)
    fn parse_fields_paren(&mut self) -> PResult<Vec<(String, Type)>> {
        let mut fields = Vec::new();
        self.expect(Tok::LParen, "'('")?;
        if *self.peek() != Tok::RParen {
            loop {
                let n = self.ident("نام فیلد")?;
                self.expect(Tok::Colon, "':'")?;
                fields.push((n, self.parse_type()?));
                if *self.peek() == Tok::Comma {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(Tok::RParen, "')'")?;
        Ok(fields)
    }

    /// بدنه‌ی تورفته‌ی struct یا enum: هر خط یک عضو
    fn parse_member_block<T>(&mut self, mut item: impl FnMut(&mut Self) -> PResult<T>) -> PResult<Vec<T>> {
        self.expect(Tok::Colon, "':'")?;
        self.expect(Tok::Newline, "خط جدید بعد از ':'")?;
        self.expect(Tok::Indent, "تورفتگی")?;
        let mut out = Vec::new();
        loop {
            while *self.peek() == Tok::Newline {
                self.advance();
            }
            if matches!(self.peek(), Tok::Dedent | Tok::Eof) {
                if *self.peek() == Tok::Dedent {
                    self.advance();
                }
                break;
            }
            out.push(item(self)?);
            self.end_stmt()?;
        }
        Ok(out)
    }

    fn parse_struct(&mut self) -> PResult<StructDef> {
        let line = self.line();
        self.advance(); // struct
        let name = self.ident("نام ساختار")?;
        let type_params: Vec<String> = self.parse_type_params()?.into_iter().map(|(n, _)| n).collect();
        let mut fields = self.parse_member_block(|p| {
            let n = p.ident("نام فیلد")?;
            p.expect(Tok::Colon, "':'")?;
            Ok((n, p.parse_type()?))
        })?;
        for (_, t) in &mut fields {
            paramize(t, &type_params);
        }
        Ok(StructDef { name, type_params, fields, line })
    }

    fn parse_enum(&mut self) -> PResult<EnumDef> {
        let line = self.line();
        self.advance(); // enum
        let name = self.ident("نام شمارش")?;
        let variants = self.parse_member_block(|p| {
            let n = p.ident("نام حالت")?;
            let fields = if *p.peek() == Tok::LParen { p.parse_fields_paren()? } else { Vec::new() };
            Ok((n, fields))
        })?;
        Ok(EnumDef { name, variants, line })
    }

    pub fn parse_program(&mut self) -> PResult<Program> {
        let mut funcs = Vec::new();
        let mut structs = Vec::new();
        let mut imports = Vec::new();
        let mut traits = Vec::new();
        let mut impls = Vec::new();
        let mut enums = Vec::new();
        let mut globals = Vec::new();
        let mut main = Vec::new();
        loop {
            while *self.peek() == Tok::Newline {
                self.advance();
            }
            if *self.peek() == Tok::Eof {
                break;
            }
            if *self.peek() == Tok::Trait {
                traits.push(self.parse_trait()?);
            } else if *self.peek() == Tok::Impl {
                let (imp, fs) = self.parse_impl()?;
                impls.push(imp);
                funcs.extend(fs);
            } else if *self.peek() == Tok::Import {
                let line = self.line();
                self.advance();
                let mut segs = vec![self.ident("نام ماژول")?];
                while *self.peek() == Tok::Dot {
                    self.advance();
                    segs.push(self.ident("نام ماژول")?);
                }
                self.end_stmt()?;
                imports.push((segs, line));
            } else if *self.peek() == Tok::Struct {
                structs.push(self.parse_struct()?);
            } else if *self.peek() == Tok::Enum {
                enums.push(self.parse_enum()?);
            } else if *self.peek() == Tok::Fn {
                funcs.push(self.parse_func()?);
            } else if *self.peek() == Tok::Global {
                // سراسری نام[: نوع] = مقدار  — همیشه تغییرپذیر و در همه‌ی توابع دیدنی
                let line = self.line();
                self.advance();
                let name = self.ident("نام متغیر سراسری")?;
                let ty = if *self.peek() == Tok::Colon {
                    self.advance();
                    Some(self.parse_type()?)
                } else {
                    None
                };
                self.expect(Tok::Assign, "'='")?;
                let value = self.parse_expr()?;
                self.end_stmt()?;
                globals.push(Global { name, ty, value, line });
            } else {
                main.push(self.parse_stmt()?);
            }
        }
        Ok(Program { traits, impls, imports, structs, enums, globals, funcs, main })
    }

    /// `[T, U: Shape + Show]`
    fn parse_type_params(&mut self) -> PResult<Vec<(String, Vec<String>)>> {
        let mut out = Vec::new();
        if *self.peek() != Tok::LBracket {
            return Ok(out);
        }
        self.advance();
        loop {
            let n = self.ident("نام پارامتر نوع")?;
            let mut bounds = Vec::new();
            if *self.peek() == Tok::Colon {
                self.advance();
                bounds.push(self.ident("نام رابط")?);
                while *self.peek() == Tok::Plus {
                    self.advance();
                    bounds.push(self.ident("نام رابط")?);
                }
            }
            out.push((n, bounds));
            if *self.peek() == Tok::Comma {
                self.advance();
            } else {
                break;
            }
        }
        self.expect(Tok::RBracket, "']'")?;
        Ok(out)
    }

    fn parse_func(&mut self) -> PResult<Func> {
        self.parse_func_in(None, true).map(|(f, _)| f)
    }

    /// تابع؛ در impl/trait پارامتر `self` بدون نوع می‌آید (نوعش `self_ty`). اگر بدنه نداشته باشد (اعلان trait) بدنه خالی است.
    fn parse_func_in(&mut self, self_ty: Option<&Type>, need_body: bool) -> PResult<(Func, bool)> {
        let line = self.line();
        self.advance(); // fn
        let name = self.ident("نام تابع")?;
        let type_params = self.parse_type_params()?;
        self.expect(Tok::LParen, "'('")?;
        let mut params = Vec::new();
        if *self.peek() != Tok::RParen {
            loop {
                let pname = self.ident("نام پارامتر")?;
                if pname == "self" && self_ty.is_some() && *self.peek() != Tok::Colon {
                    params.push(Param { name: pname, ty: self_ty.unwrap().clone() });
                    if *self.peek() == Tok::Comma {
                        self.advance();
                        continue;
                    }
                    break;
                }
                self.expect(Tok::Colon, "':' بعد از نام پارامتر")?;
                let ty = self.parse_type()?;
                params.push(Param { name: pname, ty });
                if *self.peek() == Tok::Comma {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(Tok::RParen, "')'")?;
        let ret = if *self.peek() == Tok::Arrow {
            self.advance();
            self.parse_type()?
        } else {
            Type::Unit
        };
        let has_body = *self.peek() == Tok::Colon;
        let body = if has_body || need_body { self.parse_block()? } else { Vec::new() };
        let mut f = Func { name, type_params, params, ret, body, line };
        let names: Vec<String> = f.type_params.iter().map(|(n, _)| n.clone()).collect();
        if !names.is_empty() {
            paramize_func(&mut f, &names);
        }
        Ok((f, has_body))
    }

    fn parse_trait(&mut self) -> PResult<TraitDef> {
        let line = self.line();
        self.advance(); // trait
        let name = self.ident("نام رابط")?;
        let self_ty = Type::Param("Self".into());
        let methods = self.parse_member_block(|p| {
            if *p.peek() != Tok::Fn {
                return p.fail(format!("انتظار {} بود ولی {:?} دیده شد", "'fn'", p.peek()));
            }
            let (f, _) = p.parse_func_in(Some(&self_ty), false)?;
            let params: Vec<Type> = f.params.iter().filter(|q| q.name != "self").map(|q| q.ty.clone()).collect();
            Ok((f.name, params, f.ret))
        })?;
        Ok(TraitDef { name, methods, line })
    }

    /// `impl Shape for Circle:` یا `impl Circle:`؛ متدها با نام «Circle.area» برگردانده می‌شوند
    fn parse_impl(&mut self) -> PResult<(ImplDef, Vec<Func>)> {
        let line = self.line();
        self.advance(); // impl
        let first = self.parse_type()?;
        let (trait_name, target) = if matches!(self.peek(), Tok::For) {
            self.advance();
            let target = self.parse_type()?;
            match first {
                Type::Named(n) => (Some(n), target),
                other => (Some(other.name()), target),
            }
        } else {
            (None, first)
        };
        let key = type_key(&target);
        let tgt = target.clone();
        let funcs = self.parse_member_block_funcs(&tgt)?;
        let mut methods = Vec::new();
        let mut out = Vec::new();
        for mut f in funcs {
            methods.push(f.name.clone());
            f.name = format!("{}.{}", key, f.name);
            out.push(f);
        }
        Ok((ImplDef { trait_name, target, methods, line }, out))
    }

    fn parse_member_block_funcs(&mut self, target: &Type) -> PResult<Vec<Func>> {
        self.expect(Tok::Colon, "':'")?;
        self.expect(Tok::Newline, "خط جدید بعد از ':'")?;
        self.expect(Tok::Indent, "تورفتگی")?;
        let mut out = Vec::new();
        loop {
            while *self.peek() == Tok::Newline {
                self.advance();
            }
            if matches!(self.peek(), Tok::Dedent | Tok::Eof) {
                if *self.peek() == Tok::Dedent {
                    self.advance();
                }
                break;
            }
            if *self.peek() != Tok::Fn {
                return self.fail(format!("انتظار {} بود ولی {:?} دیده شد", "'fn'", self.peek()));
            }
            out.push(self.parse_func_in(Some(target), true)?.0);
        }
        Ok(out)
    }

    fn parse_block(&mut self) -> PResult<Vec<Stmt>> {
        self.expect(Tok::Colon, "':'")?;
        self.expect(Tok::Newline, "خط جدید بعد از ':'")?;
        self.expect(Tok::Indent, "تورفتگی")?;
        let mut stmts = Vec::new();
        loop {
            while *self.peek() == Tok::Newline {
                self.advance();
            }
            if *self.peek() == Tok::Dedent {
                self.advance();
                break;
            }
            if *self.peek() == Tok::Eof {
                break;
            }
            stmts.push(self.parse_stmt()?);
        }
        Ok(stmts)
    }

    fn parse_stmt(&mut self) -> PResult<Stmt> {
        let line = self.line();
        match self.peek().clone() {
            Tok::Let | Tok::Var => {
                let mutable = *self.peek() == Tok::Var;
                self.advance();
                let name = self.ident("نام متغیر")?;
                let ty = if *self.peek() == Tok::Colon {
                    self.advance();
                    Some(self.parse_type()?)
                } else {
                    None
                };
                self.expect(Tok::Assign, "'='")?;
                let value = self.parse_expr()?;
                self.end_stmt()?;
                Ok(Stmt::Let { name, mutable, ty, value, line })
            }
            Tok::If => {
                self.advance();
                let cond = self.parse_expr()?;
                let body = self.parse_block()?;
                let mut branches = vec![(cond, body)];
                let mut else_body = None;
                loop {
                    match self.peek() {
                        Tok::Elif => {
                            self.advance();
                            let c = self.parse_expr()?;
                            let b = self.parse_block()?;
                            branches.push((c, b));
                        }
                        Tok::Else => {
                            self.advance();
                            else_body = Some(self.parse_block()?);
                            break;
                        }
                        _ => break,
                    }
                }
                Ok(Stmt::If { branches, else_body, line })
            }
            Tok::While => {
                self.advance();
                let cond = self.parse_expr()?;
                let body = self.parse_block()?;
                Ok(Stmt::While { cond, body, line })
            }
            Tok::For => {
                self.advance();
                let var = self.ident("نام متغیر حلقه")?;
                self.expect(Tok::In, "'in'")?;
                let start = self.parse_expr()?;
                if *self.peek() != Tok::DotDot {
                    // for x in xs:
                    let body = self.parse_block()?;
                    return Ok(Stmt::ForEach { var, iter: start, body, line });
                }
                self.advance();
                let end = self.parse_expr()?;
                let body = self.parse_block()?;
                Ok(Stmt::For { var, start, end, body, line })
            }
            Tok::Return => {
                self.advance();
                let value = if *self.peek() == Tok::Newline {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                self.end_stmt()?;
                Ok(Stmt::Return(value, line))
            }
            Tok::Break => {
                self.advance();
                self.end_stmt()?;
                Ok(Stmt::Break(line))
            }
            Tok::Continue => {
                self.advance();
                self.end_stmt()?;
                Ok(Stmt::Continue(line))
            }
            Tok::Match => {
                self.advance();
                let subject = self.parse_expr()?;
                let arms = self.parse_member_block_arms()?;
                Ok(Stmt::Match { subject, arms, line })
            }
            _ => {
                let e = self.parse_expr()?;
                // انتساب: x = e، x += e، p.f = e، xs[i] = e
                if matches!(self.peek(), Tok::Assign | Tok::PlusEq | Tok::MinusEq | Tok::StarEq | Tok::SlashEq) {
                    let op = self.advance();
                    let rhs = self.parse_expr()?;
                    self.end_stmt()?;
                    let bin = match op {
                        Tok::PlusEq => Some(BinOp::Add),
                        Tok::MinusEq => Some(BinOp::Sub),
                        Tok::StarEq => Some(BinOp::Mul),
                        Tok::SlashEq => Some(BinOp::Div),
                        _ => None,
                    };
                    let value = match bin {
                        Some(b) => Expr::Binary(b, Box::new(e.clone()), Box::new(rhs), line),
                        None => rhs,
                    };
                    return match e {
                        Expr::Var(name, _) => Ok(Stmt::Assign { name, value, line }),
                        Expr::Field(..) | Expr::Index(..) => Ok(Stmt::AssignPath { target: e, value, line }),
                        _ => self.fail("مقصد انتساب نامعتبر است".to_string()),
                    };
                }
                self.end_stmt()?;
                Ok(Stmt::Expr(e, line))
            }
        }
    }

    /// شاخه‌های match: «الگو:» و بلوک تورفته
    fn parse_member_block_arms(&mut self) -> PResult<Vec<Arm>> {
        self.expect(Tok::Colon, "':'")?;
        self.expect(Tok::Newline, "خط جدید بعد از ':'")?;
        self.expect(Tok::Indent, "تورفتگی")?;
        let mut arms = Vec::new();
        loop {
            while *self.peek() == Tok::Newline {
                self.advance();
            }
            if matches!(self.peek(), Tok::Dedent | Tok::Eof) {
                if *self.peek() == Tok::Dedent {
                    self.advance();
                }
                break;
            }
            let line = self.line();
            let pat = self.parse_pattern()?;
            let body = self.parse_block()?;
            arms.push(Arm { pat, body, line });
        }
        Ok(arms)
    }

    fn parse_pattern(&mut self) -> PResult<Pattern> {
        match self.advance() {
            Tok::Int(v) => Ok(Pattern::Int(v)),
            Tok::Minus => match self.advance() {
                Tok::Int(v) => Ok(Pattern::Int(-v)),
                other => self.fail(format!("انتظار {} بود ولی {:?} دیده شد", "الگو", other)),
            },
            Tok::Str(s) => Ok(Pattern::Str(s)),
            Tok::True => Ok(Pattern::Bool(true)),
            Tok::False => Ok(Pattern::Bool(false)),
            Tok::Ident(n) if n == "_" => Ok(Pattern::Wild),
            Tok::Ident(n) => {
                let mut binds = Vec::new();
                if *self.peek() == Tok::LParen {
                    self.advance();
                    if *self.peek() != Tok::RParen {
                        loop {
                            binds.push(self.ident("نام متغیر")?);
                            if *self.peek() == Tok::Comma {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(Tok::RParen, "')'")?;
                }
                Ok(Pattern::Variant(n, binds))
            }
            other => self.fail(format!("انتظار {} بود ولی {:?} دیده شد", "الگو", other)),
        }
    }

    /// آرگومان‌ها تا ')'؛ هر کدام می‌تواند «نام: مقدار» باشد
    fn parse_args(&mut self) -> PResult<Vec<(Option<String>, Expr)>> {
        let mut args = Vec::new();
        if *self.peek() != Tok::RParen {
            loop {
                let named = match (self.peek().clone(), self.peek_at(1).clone()) {
                    (Tok::Ident(n), Tok::Colon) => {
                        self.advance();
                        self.advance();
                        Some(n)
                    }
                    _ => None,
                };
                args.push((named, self.parse_expr()?));
                if *self.peek() == Tok::Comma {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(Tok::RParen, "')'")?;
        Ok(args)
    }

    fn parse_expr(&mut self) -> PResult<Expr> {
        self.parse_pipe()
    }

    /// لوله‌ی داده: `x |> f(a)` همان `f(x, a)` است (کمترین تقدم)
    fn parse_pipe(&mut self) -> PResult<Expr> {
        let mut left = self.parse_or()?;
        while *self.peek() == Tok::Pipe {
            let line = self.line();
            self.advance();
            let right = self.parse_or()?;
            left = match right {
                Expr::Call(name, mut args, l) => {
                    args.insert(0, left);
                    Expr::Call(name, args, l)
                }
                Expr::CallNamed(name, mut args, l) => {
                    args.insert(0, (None, left));
                    Expr::CallNamed(name, args, l)
                }
                Expr::Var(name, l) => Expr::Call(name, vec![left], l),
                Expr::Method(base, m, mut args, l) => {
                    // x |> obj.f(a) همان obj.f(x, a)
                    args.insert(0, (None, left));
                    Expr::Method(base, m, args, l)
                }
                _ => return Err(format!("خطا [خط {}]: {}", line, "سمت راست |> باید فراخوانی تابع باشد")),
            };
        }
        Ok(left)
    }

    /// آیا پس از '(' جاری یک تابع بی‌نام است؟ (پرانتز متناظر و سپس '=>')
    fn lambda_ahead(&self) -> bool {
        let mut depth = 1;
        let mut k = 0;
        loop {
            match self.peek_at(k) {
                Tok::LParen => depth += 1,
                Tok::RParen => {
                    depth -= 1;
                    if depth == 0 {
                        return *self.peek_at(k + 1) == Tok::FatArrow;
                    }
                }
                Tok::Eof | Tok::Newline => return false,
                _ => {}
            }
            k += 1;
        }
    }

    fn parse_or(&mut self) -> PResult<Expr> {
        let mut left = self.parse_and()?;
        while *self.peek() == Tok::Or {
            let line = self.line();
            self.advance();
            let right = self.parse_and()?;
            left = Expr::Binary(BinOp::Or, Box::new(left), Box::new(right), line);
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> PResult<Expr> {
        let mut left = self.parse_not()?;
        while *self.peek() == Tok::And {
            let line = self.line();
            self.advance();
            let right = self.parse_not()?;
            left = Expr::Binary(BinOp::And, Box::new(left), Box::new(right), line);
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> PResult<Expr> {
        if *self.peek() == Tok::Not {
            let line = self.line();
            self.advance();
            let inner = self.parse_not()?;
            return Ok(Expr::Unary(UnOp::Not, Box::new(inner), line));
        }
        self.parse_cmp()
    }

    fn parse_cmp(&mut self) -> PResult<Expr> {
        let left = self.parse_bitor()?;
        let op = match self.peek() {
            Tok::Eq => BinOp::Eq,
            Tok::Ne => BinOp::Ne,
            Tok::Lt => BinOp::Lt,
            Tok::Le => BinOp::Le,
            Tok::Gt => BinOp::Gt,
            Tok::Ge => BinOp::Ge,
            _ => return Ok(left),
        };
        let line = self.line();
        self.advance();
        let right = self.parse_bitor()?;
        Ok(Expr::Binary(op, Box::new(left), Box::new(right), line))
    }

    /// عملگرهای بیتی، از سست به محکم: |، ^، &، << و >> (همه محکم‌تر از مقایسه، سست‌تر از + و -)
    fn parse_bitor(&mut self) -> PResult<Expr> {
        self.parse_bin_level(0)
    }

    fn parse_bin_level(&mut self, level: usize) -> PResult<Expr> {
        if level == 4 {
            return self.parse_add();
        }
        let mut left = self.parse_bin_level(level + 1)?;
        loop {
            let op = match (level, self.peek()) {
                (0, Tok::Bar) => BinOp::BitOr,
                (1, Tok::Caret) => BinOp::BitXor,
                (2, Tok::Amp) => BinOp::BitAnd,
                (3, Tok::Shl) => BinOp::Shl,
                (3, Tok::Shr) => BinOp::Shr,
                _ => break,
            };
            let line = self.line();
            self.advance();
            let right = self.parse_bin_level(level + 1)?;
            left = Expr::Binary(op, Box::new(left), Box::new(right), line);
        }
        Ok(left)
    }

    fn parse_add(&mut self) -> PResult<Expr> {
        let mut left = self.parse_mul()?;
        loop {
            let op = match self.peek() {
                Tok::Plus => BinOp::Add,
                Tok::Minus => BinOp::Sub,
                _ => break,
            };
            let line = self.line();
            self.advance();
            let right = self.parse_mul()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right), line);
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> PResult<Expr> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Tok::Star => BinOp::Mul,
                Tok::Slash => BinOp::Div,
                Tok::Percent => BinOp::Rem,
                _ => break,
            };
            let line = self.line();
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right), line);
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> PResult<Expr> {
        if *self.peek() == Tok::Tilde {
            let line = self.line();
            self.advance();
            let inner = self.parse_unary()?;
            return Ok(Expr::Unary(UnOp::BitNot, Box::new(inner), line));
        }
        if *self.peek() == Tok::Minus {
            let line = self.line();
            self.advance();
            let inner = self.parse_unary()?;
            return Ok(Expr::Unary(UnOp::Neg, Box::new(inner), line));
        }
        self.parse_primary()
    }

    /// عبارت اصلی و پسوندها: `.field`، `.method(...)`، `[index]`
    fn parse_primary(&mut self) -> PResult<Expr> {
        let mut e = self.parse_atom()?;
        loop {
            let line = self.line();
            match self.peek() {
                Tok::Dot => {
                    self.advance();
                    let name = self.ident("نام متد یا فیلد")?;
                    if *self.peek() == Tok::LParen {
                        self.advance();
                        let args = self.parse_args()?;
                        e = Expr::Method(Box::new(e), name, args, line);
                    } else {
                        e = Expr::Field(Box::new(e), name, line);
                    }
                }
                Tok::Question => {
                    self.advance();
                    e = Expr::Try(Box::new(e), line);
                }
                Tok::LBracket => {
                    self.advance();
                    let idx = self.parse_expr()?;
                    self.expect(Tok::RBracket, "']'")?;
                    e = Expr::Index(Box::new(e), Box::new(idx), line);
                }
                _ => return Ok(e),
            }
        }
    }

    fn parse_atom(&mut self) -> PResult<Expr> {
        let line = self.line();
        match self.advance() {
            Tok::Int(v) => Ok(Expr::Int(v)),
            Tok::Float(v) => Ok(Expr::Float(v)),
            Tok::Str(s) => Ok(Expr::Str(s)),
            Tok::InterpStr(parts) => {
                // "a \{x} b" -> "a " + str(x) + " b"
                let mut acc: Option<Expr> = None;
                for (is_code, text) in parts {
                    let piece = if is_code {
                        let mut toks = crate::lexer::lex(text.trim())?;
                        for t in &mut toks {
                            t.line = line;
                        }
                        let mut sub = Parser::new(toks);
                        let e = sub.parse_expr()?;
                        Expr::Call("str".to_string(), vec![e], line)
                    } else if text.is_empty() {
                        continue;
                    } else {
                        Expr::Str(text)
                    };
                    acc = Some(match acc {
                        None => piece,
                        Some(a) => Expr::Binary(BinOp::Add, Box::new(a), Box::new(piece), line),
                    });
                }
                Ok(acc.unwrap_or(Expr::Str(String::new())))
            }
            Tok::True => Ok(Expr::Bool(true)),
            Tok::False => Ok(Expr::Bool(false)),
            Tok::Ident(name) => {
                if *self.peek() == Tok::LParen {
                    self.advance();
                    let args = self.parse_args()?;
                    if args.iter().any(|(n, _)| n.is_some()) {
                        Ok(Expr::CallNamed(name, args, line))
                    } else {
                        Ok(Expr::Call(name, args.into_iter().map(|(_, e)| e).collect(), line))
                    }
                } else {
                    Ok(Expr::Var(name, line))
                }
            }
            Tok::LParen if self.lambda_ahead() => {
                let mut params = Vec::new();
                if *self.peek() != Tok::RParen {
                    loop {
                        let n = self.ident("نام پارامتر")?;
                        let t = if *self.peek() == Tok::Colon {
                            self.advance();
                            Some(self.parse_type()?)
                        } else {
                            None
                        };
                        params.push((n, t));
                        if *self.peek() == Tok::Comma {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }
                self.expect(Tok::RParen, "')'")?;
                self.expect(Tok::FatArrow, "'=>'")?;
                let body = self.parse_expr()?;
                Ok(Expr::Lambda(params, Box::new(body), line))
            }
            Tok::LParen => {
                let e = self.parse_expr()?;
                self.expect(Tok::RParen, "')'")?;
                Ok(e)
            }
            Tok::LBracket => {
                let mut items = Vec::new();
                if *self.peek() != Tok::RBracket {
                    loop {
                        items.push(self.parse_expr()?);
                        if *self.peek() == Tok::Comma {
                            self.advance();
                            if *self.peek() == Tok::RBracket {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                }
                self.expect(Tok::RBracket, "']'")?;
                Ok(Expr::Array(items, line))
            }
            Tok::LBrace => {
                let mut pairs = Vec::new();
                if *self.peek() != Tok::RBrace {
                    loop {
                        let k = self.parse_expr()?;
                        self.expect(Tok::Colon, "':'")?;
                        let v = self.parse_expr()?;
                        pairs.push((k, v));
                        if *self.peek() == Tok::Comma {
                            self.advance();
                            if *self.peek() == Tok::RBrace {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                }
                self.expect(Tok::RBrace, "'}'")?;
                Ok(Expr::MapLit(pairs, line))
            }
            other => Err(format!("خطا [خط {}]: عبارت نامعتبر: {:?}", line, other)),
        }
    }
}

/// نام‌های پارامتر نوع را از Named به Param تبدیل می‌کند
fn paramize(t: &mut Type, names: &[String]) {
    match t {
        Type::Named(n) if names.contains(n) => *t = Type::Param(n.clone()),
        Type::Array(i) | Type::Option(i) => paramize(i, names),
        Type::Map(k, v) | Type::Result(k, v) => {
            paramize(k, names);
            paramize(v, names);
        }
        Type::Func(ps, r) => {
            for p in ps {
                paramize(p, names);
            }
            paramize(r, names);
        }
        Type::App(_, args) => {
            for a in args {
                paramize(a, names);
            }
        }
        _ => {}
    }
}

fn paramize_expr(e: &mut Expr, names: &[String]) {
    match e {
        Expr::Lambda(ps, body, _) => {
            for (_, t) in ps.iter_mut() {
                if let Some(t) = t {
                    paramize(t, names);
                }
            }
            paramize_expr(body, names);
        }
        Expr::Unary(_, x, _) | Expr::Try(x, _) | Expr::Field(x, _, _) => paramize_expr(x, names),
        Expr::Binary(_, a, b, _) | Expr::Index(a, b, _) => {
            paramize_expr(a, names);
            paramize_expr(b, names);
        }
        Expr::Call(_, args, _) | Expr::Array(args, _) => args.iter_mut().for_each(|a| paramize_expr(a, names)),
        Expr::CallNamed(_, args, _) => args.iter_mut().for_each(|(_, a)| paramize_expr(a, names)),
        Expr::Method(b, _, args, _) => {
            paramize_expr(b, names);
            args.iter_mut().for_each(|(_, a)| paramize_expr(a, names));
        }
        Expr::MapLit(ps, _) => ps.iter_mut().for_each(|(k, v)| {
            paramize_expr(k, names);
            paramize_expr(v, names);
        }),
        _ => {}
    }
}

fn paramize_stmts(stmts: &mut [Stmt], names: &[String]) {
    for s in stmts {
        match s {
            Stmt::Let { ty, value, .. } => {
                if let Some(t) = ty {
                    paramize(t, names);
                }
                paramize_expr(value, names);
            }
            Stmt::Assign { value, .. } | Stmt::Expr(value, _) => paramize_expr(value, names),
            Stmt::AssignPath { target, value, .. } => {
                paramize_expr(target, names);
                paramize_expr(value, names);
            }
            Stmt::If { branches, else_body, .. } => {
                for (c, b) in branches {
                    paramize_expr(c, names);
                    paramize_stmts(b, names);
                }
                if let Some(b) = else_body {
                    paramize_stmts(b, names);
                }
            }
            Stmt::While { cond, body, .. } => {
                paramize_expr(cond, names);
                paramize_stmts(body, names);
            }
            Stmt::For { body, .. } => paramize_stmts(body, names),
            Stmt::ForEach { iter, body, .. } => {
                paramize_expr(iter, names);
                paramize_stmts(body, names);
            }
            Stmt::Match { subject, arms, .. } => {
                paramize_expr(subject, names);
                for a in arms {
                    paramize_stmts(&mut a.body, names);
                }
            }
            Stmt::Return(Some(e), _) => paramize_expr(e, names),
            _ => {}
        }
    }
}

fn paramize_func(f: &mut Func, names: &[String]) {
    for q in &mut f.params {
        paramize(&mut q.ty, names);
    }
    paramize(&mut f.ret, names);
    paramize_stmts(&mut f.body, names);
}
