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

    fn parse_type(&mut self) -> PResult<Type> {
        let name = self.ident("نام نوع")?;
        match Type::from_name(&name) {
            Some(t) => Ok(t),
            None => self.fail(format!("نوع «{}» وجود ندارد (Int, Float, Bool, Str, Unit)", name)),
        }
    }

    pub fn parse_program(&mut self) -> PResult<Program> {
        let mut funcs = Vec::new();
        let mut globals = Vec::new();
        let mut main = Vec::new();
        loop {
            while *self.peek() == Tok::Newline {
                self.advance();
            }
            if *self.peek() == Tok::Eof {
                break;
            }
            if *self.peek() == Tok::Fn {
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
        Ok(Program { globals, funcs, main })
    }

    fn parse_func(&mut self) -> PResult<Func> {
        let line = self.line();
        self.advance(); // fn
        let name = self.ident("نام تابع")?;
        self.expect(Tok::LParen, "'('")?;
        let mut params = Vec::new();
        if *self.peek() != Tok::RParen {
            loop {
                let pname = self.ident("نام پارامتر")?;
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
        let body = self.parse_block()?;
        Ok(Func { name, params, ret, body, line })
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
                self.expect(Tok::DotDot, "'..'")?;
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
            Tok::Ident(name)
                if matches!(
                    self.peek_at(1),
                    Tok::Assign | Tok::PlusEq | Tok::MinusEq | Tok::StarEq | Tok::SlashEq
                ) =>
            {
                self.advance(); // نام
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
                    Some(b) => Expr::Binary(
                        b,
                        Box::new(Expr::Var(name.clone(), line)),
                        Box::new(rhs),
                        line,
                    ),
                    None => rhs,
                };
                Ok(Stmt::Assign { name, value, line })
            }
            _ => {
                let e = self.parse_expr()?;
                self.end_stmt()?;
                Ok(Stmt::Expr(e, line))
            }
        }
    }

    fn parse_expr(&mut self) -> PResult<Expr> {
        self.parse_or()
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
        let left = self.parse_add()?;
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
        let right = self.parse_add()?;
        Ok(Expr::Binary(op, Box::new(left), Box::new(right), line))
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
        if *self.peek() == Tok::Minus {
            let line = self.line();
            self.advance();
            let inner = self.parse_unary()?;
            return Ok(Expr::Unary(UnOp::Neg, Box::new(inner), line));
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> PResult<Expr> {
        let line = self.line();
        match self.advance() {
            Tok::Int(v) => Ok(Expr::Int(v)),
            Tok::Float(v) => Ok(Expr::Float(v)),
            Tok::Str(s) => Ok(Expr::Str(s)),
            Tok::True => Ok(Expr::Bool(true)),
            Tok::False => Ok(Expr::Bool(false)),
            Tok::Ident(name) => {
                if *self.peek() == Tok::LParen {
                    self.advance();
                    let mut args = Vec::new();
                    if *self.peek() != Tok::RParen {
                        loop {
                            args.push(self.parse_expr()?);
                            if *self.peek() == Tok::Comma {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(Tok::RParen, "')'")?;
                    Ok(Expr::Call(name, args, line))
                } else {
                    Ok(Expr::Var(name, line))
                }
            }
            Tok::LParen => {
                let e = self.parse_expr()?;
                self.expect(Tok::RParen, "')'")?;
                Ok(e)
            }
            other => Err(format!("خطا [خط {}]: عبارت نامعتبر: {:?}", line, other)),
        }
    }
}
