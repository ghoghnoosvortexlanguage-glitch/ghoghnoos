#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Int(i64),
    Float(f64),
    Str(String),
    /// رشته‌ی درون‌یابی‌شده: تکه‌ها (کد؟، متن)؛ `"x = \{x}"`
    InterpStr(Vec<(bool, String)>),
    Ident(String),
    Fn,
    Let,
    Var,
    Global,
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
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Dot,
    /// `=>` در تابع بی‌نام
    FatArrow,
    /// `|>` لوله‌ی داده
    Pipe,
    /// `?` پخش خطا
    Question,
    Struct,
    Enum,
    Match,
    Import,
    Trait,
    Impl,
    Comma,
    Colon,
    Arrow,
    DotDot,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    /// عملگرهای بیتی: & | ^ << >> ~
    Amp,
    Bar,
    Caret,
    Shl,
    Shr,
    Tilde,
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

// کلمات کلیدی فقط انگلیسی (D-037)؛ متن رشته‌ها و پیام‌ها می‌تواند فارسی باشد
fn keyword(s: &str) -> Option<Tok> {
    Some(match s {
        "fn" => Tok::Fn,
        "let" => Tok::Let,
        "var" => Tok::Var,
        "global" => Tok::Global,
        "return" => Tok::Return,
        "if" => Tok::If,
        "elif" => Tok::Elif,
        "else" => Tok::Else,
        "while" => Tok::While,
        "for" => Tok::For,
        "in" => Tok::In,
        "true" => Tok::True,
        "false" => Tok::False,
        "and" => Tok::And,
        "or" => Tok::Or,
        "not" => Tok::Not,
        "break" => Tok::Break,
        "continue" => Tok::Continue,
        "struct" => Tok::Struct,
        "enum" => Tok::Enum,
        "match" => Tok::Match,
        "import" => Tok::Import,
        "trait" => Tok::Trait,
        "impl" => Tok::Impl,
        _ => return None,
    })
}

/// کلمات کلیدی فارسیِ نسخه‌های قبل؛ فقط برای پیام خطای راهنما (D-037)
fn old_persian_keyword(s: &str) -> Option<&'static str> {
    Some(match s {
        "تابع" => "fn",
        "بگذار" => "let",
        "متغیر" => "var",
        "سراسری" => "global",
        "برگردان" => "return",
        "اگر" => "if",
        "وگرنه_اگر" => "elif",
        "وگرنه" => "else",
        "تا_وقتی" => "while",
        "برای" => "for",
        "درست" => "true",
        "نادرست" => "false",
        "بشکن" => "break",
        "ادامه" => "continue",
        "چاپ" => "print",
        _ => return None,
    })
}

/// رقم عدد در کد فقط لاتین است (D-037)
fn ascii_digit(c: char) -> Option<char> {
    if c.is_ascii_digit() {
        Some(c)
    } else {
        None
    }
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
            '0' if i + 1 < n && (chars[i + 1] == 'x' || chars[i + 1] == 'X') => {
                // عدد شانزده‌شانزدهی (مثلاً رنگ 0xFF102030)
                i += 2;
                let start = i;
                while i < n && (chars[i].is_ascii_hexdigit() || chars[i] == '_') {
                    i += 1;
                }
                let text: String = chars[start..i].iter().filter(|c| **c != '_').collect();
                match i64::from_str_radix(&text, 16) {
                    Ok(v) => toks.push(tk(Tok::Int(v), line)),
                    Err(_) => return lex_err(line, "عدد شانزده‌شانزدهی نامعتبر"),
                }
            }
            c if ascii_digit(c).is_some() => {
                let start = i;
                while i < n && ascii_digit(chars[i]).is_some() {
                    i += 1;
                }
                let mut is_float = false;
                if i + 1 < n && chars[i] == '.' && ascii_digit(chars[i + 1]).is_some() {
                    is_float = true;
                    i += 1;
                    while i < n && ascii_digit(chars[i]).is_some() {
                        i += 1;
                    }
                }
                let mut text: String = chars[start..i]
                    .iter()
                    .map(|c| ascii_digit(*c).unwrap_or('.'))
                    .collect();
                // نماد علمی: 1e3، 2.5e-4، 6E+23 (همیشه Float)
                if i < n && (chars[i] == 'e' || chars[i] == 'E') {
                    let mut j = i + 1;
                    if j < n && (chars[j] == '+' || chars[j] == '-') {
                        j += 1;
                    }
                    if j < n && ascii_digit(chars[j]).is_some() {
                        text.push('e');
                        if chars[i + 1] == '-' {
                            text.push('-');
                        }
                        while j < n && ascii_digit(chars[j]).is_some() {
                            text.push(ascii_digit(chars[j]).unwrap_or('0'));
                            j += 1;
                        }
                        i = j;
                        is_float = true;
                    }
                }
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
                let mut parts: Vec<(bool, String)> = Vec::new();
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
                        if chars[i] == '{' {
                            // \{ عبارت } : درون‌یابی تا آکولاد بسته‌ی متناظر
                            let mut depth = 1;
                            let mut code = String::new();
                            i += 1;
                            while i < n && chars[i] != '\n' {
                                match chars[i] {
                                    '{' => depth += 1,
                                    '}' => {
                                        depth -= 1;
                                        if depth == 0 {
                                            break;
                                        }
                                    }
                                    _ => {}
                                }
                                code.push(chars[i]);
                                i += 1;
                            }
                            if i >= n || chars[i] != '}' {
                                return lex_err(start_line, "رشته بسته نشده است");
                            }
                            i += 1;
                            parts.push((false, std::mem::take(&mut s)));
                            parts.push((true, code));
                            continue;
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
                if parts.is_empty() {
                    toks.push(tk(Tok::Str(s), start_line));
                } else {
                    parts.push((false, s));
                    toks.push(tk(Tok::InterpStr(parts), start_line));
                }
            }
            '(' => {
                depth += 1;
                toks.push(tk(Tok::LParen, line));
                i += 1;
            }
            ')' | ']' | '}' => {
                depth -= 1;
                if depth < 0 {
                    return lex_err(line, "پرانتز بسته اضافی");
                }
                toks.push(tk(
                    match c {
                        ')' => Tok::RParen,
                        ']' => Tok::RBracket,
                        _ => Tok::RBrace,
                    },
                    line,
                ));
                i += 1;
            }
            '[' | '{' => {
                // درون [] و {} مثل () خط جدید پایان دستور نیست
                depth += 1;
                toks.push(tk(if c == '[' { Tok::LBracket } else { Tok::LBrace }, line));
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
            '|' if next == Some('>') => {
                toks.push(tk(Tok::Pipe, line));
                i += 2;
            }
            '|' => {
                toks.push(tk(Tok::Bar, line));
                i += 1;
            }
            '&' => {
                toks.push(tk(Tok::Amp, line));
                i += 1;
            }
            '^' => {
                toks.push(tk(Tok::Caret, line));
                i += 1;
            }
            '~' => {
                toks.push(tk(Tok::Tilde, line));
                i += 1;
            }
            '?' => {
                toks.push(tk(Tok::Question, line));
                i += 1;
            }
            '=' => {
                if next == Some('>') {
                    toks.push(tk(Tok::FatArrow, line));
                    i += 2;
                } else if next == Some('=') {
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
                if next == Some('<') {
                    toks.push(tk(Tok::Shl, line));
                    i += 2;
                } else if next == Some('=') {
                    toks.push(tk(Tok::Le, line));
                    i += 2;
                } else {
                    toks.push(tk(Tok::Lt, line));
                    i += 1;
                }
            }
            '>' => {
                if next == Some('>') {
                    toks.push(tk(Tok::Shr, line));
                    i += 2;
                } else if next == Some('=') {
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
                    toks.push(tk(Tok::Dot, line));
                    i += 1;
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
                if let Some(en) = old_persian_keyword(&word) {
                    return lex_err(
                        line,
                        &format!("کلمه‌ی کلیدی «{}» در زبان نیست؛ کد ققنوس انگلیسی است: از «{}» استفاده کنید", word, en),
                    );
                }
                let tok = match keyword(&word) {
                    Some(t) => t,
                    None => Tok::Ident(word),
                };
                toks.push(tk(tok, line));
            }
            c if ('۰'..='۹').contains(&c) || ('٠'..='٩').contains(&c) => {
                return lex_err(line, "رقم فارسی/عربی در کد مجاز نیست؛ از رقم لاتین (0-9) استفاده کنید (درون رشته مجاز است)");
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
