use std::fs::{File, self};
use std::io::{self, Read};
use std::path::Path;
use std::iter::Iterator;

struct Lexer<'a> {
    content: &'a [char],
}

#[derive(Debug, Clone)]
enum Precedence {
    None = 0,
    Assignment,
    Equality,
    Comparison,
    Term,
    Factor,
    Group,
    Primary,
}

#[derive(Debug, Clone)]
enum Token<'a> {
    Plus(Precedence),
    Minus(Precedence),
    Star(Precedence),
    Slash(Precedence),
    Greater(Precedence),
    Less(Precedence),
    Equal(Precedence),

    LeftParen(Precedence),
    RightParen(Precedence),

    // TODO : add more token

    Number(Precedence, &'a [char]),
    Unknown(&'a [char]),
    None,
}

impl<'a> Token<'a> {
    fn get_precedence(&self) -> i32 {
        match self {
            Token::Plus(p) => (*p).clone() as i32,
            Token::Minus(p) => (*p).clone() as i32,
            Token::Star(p) => (*p).clone() as i32,
            Token::Slash(p) => (*p).clone() as i32,
            Token::Greater(p) => (*p).clone() as i32,
            Token::Less(p) => (*p).clone() as i32,
            Token::Equal(p) => (*p).clone() as i32,

            Token::LeftParen(p) => (*p).clone() as i32,
            Token::RightParen(p) => (*p).clone() as i32,

            Token::Number(p, _) => (*p).clone() as i32,
            Token::Unknown(_) => -1,
            Token::None => -1,
        }
    }
}

impl<'a> Lexer<'a> {
    fn new(content: &'a [char]) -> Self {
        Self { content }
    }

    fn chop_token(&mut self, i: usize) -> &'a [char] {
        let result = &self.content[0..i];
        self.content = &self.content[i..];
        return result;
    }

    fn is_numeric(&mut self) -> Option<Token<'a>> {
        if self.content[0].is_numeric() {
            let mut i = 0;
            while self.content[i].is_numeric() {
                i += 1;
            }
            if self.content[i] == '.' {
                i += 1;
            }
            while self.content[i].is_numeric() {
                i += 1;
            }
            let result = &self.content[0..i];
            self.content = &self.content[i..];
            return Some(Token::Number(Precedence::Primary, result));
        }
        None
    }

    fn is_operator(&mut self) -> Option<Token<'a>> {
        match self.content[0] {
            '+' => {
                let len = 1;
                self.chop_token(len);
                Some(Token::Plus(Precedence::Term))
            }

            '-' => {
                let len = 1;
                self.chop_token(len);
                Some(Token::Minus(Precedence::Term))
            }

            '=' => {
                let len = 1;
                self.chop_token(len);
                Some(Token::Equal(Precedence::Assignment))
            }

            '*' => {
                let len = 1;
                self.chop_token(len);
                Some(Token::Star(Precedence::Factor))
            }

            '/' => {
                let len = 1;
                self.chop_token(len);
                Some(Token::Slash(Precedence::Factor))
            }

            '>' => {
                let len = 1;
                self.chop_token(len);
                Some(Token::Greater(Precedence::Comparison))
            }

            '<' => {
                let len = 1;
                self.chop_token(len);
                Some(Token::Less(Precedence::Comparison))
            }

            '(' => {
                let len = 1;
                self.chop_token(len);
                Some(Token::LeftParen(Precedence::Group))
            }

            ')' => {
                let len = 1;
                self.chop_token(len);
                Some(Token::RightParen(Precedence::None))
            }

            // TODO : add more operator
            _ => None,
        }
    }

    fn trim_left(&mut self) {
        while self.content.len() > 0 && self.content[0] == ' ' {
            self.content = &self.content[1..];
        }
    }

    fn next_token(&mut self) -> Option<Token<'a>> {
        self.trim_left();

        if self.content.len() == 0 || self.content[0] == '\n' {
            return None;
        }

        if let Some(num_token) = self.is_numeric() {
            return Some(num_token);
        }

        if let Some(tok) = self.is_operator() {
            return Some(tok);
        }

        return Some(Token::Unknown(self.chop_token(1)));
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        return self.next_token();
    }
}

struct Parser<'a> {
    prev_token: Token<'a>,
    curr_token: Token<'a>,
    lexer: Lexer<'a>,
    stack: Vec<f64>,
}

impl<'a> Parser<'a> {
    fn new(lexer: Lexer<'a>) -> Self {
        Self {
            lexer,
            prev_token: Token::None,
            curr_token: Token::None,
            stack: Vec::new(),
        }
    }

    fn advance(&mut self) {
        self.prev_token = self.curr_token.clone();
        if let Some(tok) = self.lexer.next_token() {
            if let Token::Unknown(tok) = tok {
                panic!("Unknown token : {tok:?}");
            }

            self.curr_token = tok;
        } else {
            self.curr_token = Token::None;
        }
    }

    fn literal(&mut self) {
        match &self.prev_token {
            Token::Number(_, c) => {
                let y: String = c.into_iter().collect();
                let y: f64 = y.parse().unwrap_or_else(|_| {
                    panic!("Cannot parse {y} to number")
                });
                self.stack.push(y);
            }
            Token::LeftParen(_) => {
                self.parse_precedence(Precedence::Equality as i32);
                assert!(matches!(self.curr_token, Token::RightParen(_)));
                self.advance()
            }
            Token::Minus(prec) => {
                self.parse_precedence((prec.clone() as i32) + 1);
                let x = self.stack.pop().expect("Unexpected empty item at stack");
                self.stack.push(x * -1.0);
            }
            _ => panic!("Unexpected token {tok:?}", tok = self.prev_token),
        }
    }

    fn get_operands(&mut self) -> (f64, f64) {
        let b = self.stack.pop().expect("Unexpected empty item at stack");
        let a = self.stack.pop().expect("Unexpected empty item at stack");
        (a, b)
    }

    fn infix(&mut self) {
        match self.prev_token {
            Token::Plus(_) => {
                self.parse_precedence(self.prev_token.get_precedence() + 1);
                let (a, b) = self.get_operands();
                self.stack.push(a + b);
            }
            Token::Star(_) => {
                self.parse_precedence(self.prev_token.get_precedence() + 1);
                let (a, b) = self.get_operands();
                self.stack.push(a * b);
            }
            Token::Slash(_) => {
                self.parse_precedence(self.prev_token.get_precedence() + 1);
                let (a, b) = self.get_operands();
                self.stack.push(a / b);
            }
            Token::Minus(_) => {
                self.parse_precedence(self.prev_token.get_precedence() + 1);
                let (a, b) = self.get_operands();
                self.stack.push(a - b);
            }
            Token::RightParen(_) => {}
            _ => {
                panic!("Unexpected token at infix")
            }
        }
    }

    fn parse_precedence(&mut self, prec: i32) {
        self.advance();
        self.literal();

        while prec <= self.curr_token.get_precedence() {
            self.advance();
            self.infix();
        }
    }

    fn start_parsing(&mut self) -> Option<f64> {
        self.advance();
        self.parse_precedence(Precedence::Equality as i32);
        assert!(matches!(self.curr_token, Token::None));

        let result = self.stack.pop();
        result
    }
}

fn parse_file<P: AsRef<Path>>(file_path: P) -> f64 {
        let mut file = File::open(file_path).unwrap() ;
        let mut content = String::new();
        let _ = file.read_to_string(&mut content);

        let content = content.chars().collect::<Vec<_>>();
        let lexer = Lexer::new(&content);

        let mut parser = Parser::new(lexer);
        if let Some(result) = parser.start_parsing() {
            return result;
        } else {
            panic!("Something went wrong");
        }
}

fn main() -> io::Result<()> {
    let dir_path = "source";
    let entries = fs::read_dir(dir_path)?;
    for entry in entries {
        if let Ok(file) = entry {
            let file_path = file.path();
            let result = parse_file(&file_path);
            println!("{file_path:?} => {result}");
        }
    }

    Ok(())
}
