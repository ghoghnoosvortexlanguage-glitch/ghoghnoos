#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Int(i64),
    Float(f64),
    Str(String),
    Ident(String),
    Fn,
    Let,
    Var,
    Return,
    If,
    Elif,
    Else,
    While,
    For,
    In,
    True,
    False,
    And,
    Or,
    Not,
    Break,
    Continue,
    LParen,
    RParen,
    Comma,
    Colon,
    Arrow,
    DotDot,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Assign,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Newline,
    Indent,
    Dedent,
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub tok: Tok,
    pub line: usize,
}

fn tk(tok: Tok, line: usize) -> Token {
    Token { tok, line }
}

fn lex_err<T>(line: usize, msg: &str) -> Result<T, String> {
    Err(format!("خطا [خط {}]: {}", line, msg))
}

// کلمات کلیدی دوزبانه: انگلیسی و فارسی
fn keyword(s: &str) -> Option<Tok> {
    Some(match s {
        "fn" | "تابع" => Tok::Fn,
        "let" | "بگذار" => Tok::Let,
        "var" | "متغیر" => Tok::Var,
        "return" | "برگردان" => Tok::Return,
        "if" | "اگر" => Tok::If,
        "elif" | "وگرنه_اگر" => Tok::Elif,
        "else" | "وگرنه" => Tok::Else,
        "while" | "تا_وقتی" => Tok::While,
        "for" | "برای" => Tok::For,
        "in" | "در" => Tok::In,
        "true" | "درست" => Tok::True,
        "false" | "نادرست" => Tok::False,
        "and" | "و" => Tok::And,
        "or" | "یا" => Tok::Or,
        "not" | "نه" => Tok::Not,
        "break" | "بشکن" => Tok::Break,
        "continue" | "ادامه" => Tok::Continue,
        _ => return None,
    })
}

pub fn lex(src: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = src.chars().collect();
    let n = chars.len();
    let mut i = 0usize;
    let mut line = 1usize;
    let mut toks: Vec<Token> = Vec::new();
    let mut indents: Vec<usize> = vec![0];
    let mut depth: i32 = 0;
    let mut at_line_start = true;

    while i < n {
        if at_line_start && depth == 0 {
            let mut width = 0usize;
            while i < n && chars[i] == ' ' {
                width += 1;
                i += 1;
            }
            if i >= n {
                break;
            }
            match chars[i] {
                '\t' => return lex_err(line, "استفاده از Tab مجاز نیست؛ از فاصله استفاده کنید"),
                '\r' => {
                    i += 1;
                    continue;
                }
                '\n' => {
                    i += 1;
                    line += 1;
                    continue;
                }
                '#' => {
                    while i < n && chars[i] != '\n' {
                        i += 1;
                    }
                    continue;
                }
                _ => {}
            }
            let cur = *indents.last().unwrap();
            if width > cur {
                indents.push(width);
                toks.push(tk(Tok::Indent, line));
            } else if width < cur {
                while width < *indents.last().unwrap() {
                    indents.pop();
                    toks.push(tk(Tok::Dedent, line));
                }
                if width != *indents.last().unwrap() {
                    return lex_err(line, "تورفتگی ناسازگار با سطوح قبلی");
                }
            }
            at_line_start = false;
        }

        let c = chars[i];
        let next = if i + 1 < n { Some(chars[i + 1]) } else { None };

        match c {
            ' ' | '\r' | '\t' => {
                i += 1;
            }
            '\n' => {
                i += 1;
                line += 1;
                if depth == 0 {
                    toks.push(tk(Tok::Newline, line - 1));
                    at_line_start = true;
                }
            }
            '#' => {
                while i < n && chars[i] != '\n' {
                    i += 1;
                }
            }
            '0'..='9' => {
                let start = i;
                while i < n && chars[i].is_ascii_digit() {
                    i += 1;
                }
                let mut is_float = false;
                if i + 1 < n && chars[i] == '.' && chars[i + 1].is_ascii_digit() {
                    is_float = true;
                    i += 1;
                    while i < n && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                }
                let text: String = chars[start..i].iter().collect();
                if is_float {
                    match text.parse::<f64>() {
                        Ok(v) => toks.push(tk(Tok::Float(v), line)),
                        Err(_) => return lex_err(line, "عدد اعشاری نامعتبر"),
                    }
                } else {
                    match text.parse::<i64>() {
                        Ok(v) => toks.push(tk(Tok::Int(v), line)),
                        Err(_) => return lex_err(line, "عدد صحیح خیلی بزرگ است"),
                    }
                }
            }
            '"' => {
                let start_line = line;
                i += 1;
                let mut s = String::new();
                loop {
                    if i >= n || chars[i] == '\n' {
                        return lex_err(start_line, "رشته بسته نشده است");
                    }
                    let ch = chars[i];
                    if ch == '"' {
                        i += 1;
                        break;
                    }
                    if ch == '\\' {
                        i += 1;
                        if i >= n {
                            return lex_err(start_line, "رشته بسته نشده است");
                        }
                        match chars[i] {
                            'n' => s.push('\n'),
                            't' => s.push('\t'),
                            'r' => s.push('\r'),
                            '"' => s.push('"'),
                            '\\' => s.push('\\'),
                            '0' => s.push('\0'),
                            other => {
                                return lex_err(line, &format!("escape ناشناخته: \\{}", other))
                            }
                        }
                        i += 1;
                    } else {
                        s.push(ch);
                        i += 1;
                    }
                }
                toks.push(tk(Tok::Str(s), start_line));
            }
            '(' => {
                depth += 1;
                toks.push(tk(Tok::LParen, line));
                i += 1;
            }
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return lex_err(line, "پرانتز بسته اضافی");
                }
                toks.push(tk(Tok::RParen, line));
                i += 1;
            }
            ',' => {
                toks.push(tk(Tok::Comma, line));
                i += 1;
            }
            ':' => {
                toks.push(tk(Tok::Colon, line));
                i += 1;
            }
            '+' => {
                if next == Some('=') {
                    toks.push(tk(Tok::PlusEq, line));
                    i += 2;
                } else {
                    toks.push(tk(Tok::Plus, line));
                    i += 1;
                }
            }
            '-' => {
                if next == Some('>') {
                    toks.push(tk(Tok::Arrow, line));
                    i += 2;
                } else if next == Some('=') {
                    toks.push(tk(Tok::MinusEq, line));
                    i += 2;
                } else {
                    toks.push(tk(Tok::Minus, line));
                    i += 1;
                }
            }
            '*' => {
                if next == Some('=') {
                    toks.push(tk(Tok::StarEq, line));
                    i += 2;
                } else {
                    toks.push(tk(Tok::Star, line));
                    i += 1;
                }
            }
            '/' => {
                if next == Some('=') {
                    toks.push(tk(Tok::SlashEq, line));
                    i += 2;
                } else {
                    toks.push(tk(Tok::Slash, line));
                    i += 1;
                }
            }
            '%' => {
                toks.push(tk(Tok::Percent, line));
                i += 1;
            }
            '=' => {
                if next == Some('=') {
                    toks.push(tk(Tok::Eq, line));
                    i += 2;
                } else {
                    toks.push(tk(Tok::Assign, line));
                    i += 1;
                }
            }
            '!' => {
                if next == Some('=') {
                    toks.push(tk(Tok::Ne, line));
                    i += 2;
                } else {
                    return lex_err(line, "نویسه '!' به‌تنهایی مجاز نیست؛ از not یا != استفاده کنید");
                }
            }
            '<' => {
                if next == Some('=') {
                    toks.push(tk(Tok::Le, line));
                    i += 2;
                } else {
                    toks.push(tk(Tok::Lt, line));
                    i += 1;
                }
            }
            '>' => {
                if next == Some('=') {
                    toks.push(tk(Tok::Ge, line));
                    i += 2;
                } else {
                    toks.push(tk(Tok::Gt, line));
                    i += 1;
                }
            }
            '.' => {
                if next == Some('.') {
                    toks.push(tk(Tok::DotDot, line));
                    i += 2;
                } else {
                    return lex_err(line, "نقطه‌ی تکی هنوز در زبان تعریف نشده است");
                }
            }
            c if c.is_alphabetic() || c == '_' => {
                let start = i;
                while i < n
                    && (chars[i].is_alphanumeric() || chars[i] == '_' || chars[i] == '\u{200c}')
                {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                let tok = match keyword(&word) {
                    Some(t) => t,
                    None => Tok::Ident(word),
                };
                toks.push(tk(tok, line));
            }
            other => {
                return lex_err(line, &format!("نویسه‌ی ناشناخته: '{}'", other));
            }
        }
    }

    if depth > 0 {
        return lex_err(line, "پرانتز باز بسته نشده است");
    }
    let need_newline = match toks.last() {
        None => false,
        Some(t) => t.tok != Tok::Newline,
    };
    if need_newline {
        toks.push(tk(Tok::Newline, line));
    }
    while indents.len() > 1 {
        indents.pop();
        toks.push(tk(Tok::Dedent, line));
    }
    toks.push(tk(Tok::Eof, line));
    Ok(toks)
}
