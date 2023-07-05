use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug)]
pub enum Token {
    LeftBracket,
    RightBracket,
    If,
    Else,
    Identifier(String),
    LeftParenthesis,
    RightParenthesis,
    Func,
    Colon,
    While,
    Set,
    LineComment,
    Mul,
    Sub,
    Add,
    Slash,
    Modulo,
    NotEqual,
    Equal,
    DoubleEquals,
    Exclamation,
    NumberLiteral,
}

#[derive(Debug)]
pub enum TokenError {
    InvalidToken,
}

pub struct Lexer {
    line: usize,
    column: usize,
}

impl Lexer {
    pub fn new() -> Self {
        Self { line: 1, column: 1 }
    }

    pub fn tokenize(&mut self, input: String) -> Result<Vec<Token>, TokenError> {
        let mut tokens: Vec<Token> = Vec::new();
        let mut chars = input.chars().peekable();
        while let Some(tok_or_err) = self.get_next_token(&mut chars) {
            match tok_or_err {
                Ok(token) => tokens.push(token),
                Err(err) => return Err(err),
            };
        }
        Ok(tokens)
    }

    fn get_next_token(&mut self, chars: &mut Peekable<Chars>) -> Option<Result<Token, TokenError>> {
        if let Some(ch) = chars.next() {
            let tok_or_err = match ch {
                '(' => Ok(Token::LeftParenthesis),
                ')' => Ok(Token::RightParenthesis),
                '{' => Ok(Token::LeftBracket),
                '}' => Ok(Token::RightBracket),
                '+' => Ok(Token::Add),
                '-' => Ok(Token::Sub),
                '*' => Ok(Token::Mul),
                '%' => Ok(Token::Modulo),
                '/' => {
                    if let Some('/') = chars.peek() {
                        chars.next();
                        let comment = chars.take_while(|c| c != &'\n');
                        self.column += comment.count() + 1;
                        Ok(Token::LineComment)
                    } else {
                        Ok(Token::Slash)
                    }
                }
                '=' => {
                    if let Some(ch2) = chars.peek() {
                        match ch2 {
                            '=' => {
                                chars.next();
                                self.column += 1;
                                Ok(Token::DoubleEquals)
                            }
                            ' ' => Ok(Token::Equal),
                            _ => Err(TokenError::InvalidToken),
                        }
                    } else {
                        Ok(Token::Equal)
                    }
                }
                '!' => {
                    if let Some(ch2) = chars.next() {
                        match ch2 {
                            '=' => {
                                self.column += 1;
                                Ok(Token::NotEqual)
                            }
                            _ => Err(TokenError::InvalidToken),
                        }
                    } else {
                        Ok(Token::Exclamation)
                    }
                }
                'a'..='z' | 'A'..='Z' => {
                    let mut word = String::from(ch);
                    while let Some(ch2) = chars.peek() {
                        if ch2.is_alphanumeric() {
                            if let Some(ch2) = chars.next() {
                                word.push(ch2);
                            }
                        } else {
                            break;
                        }
                    }
                    self.column += word.len();
                    match word.as_str() {
                        "func" => Ok(Token::Func),
                        "if" => Ok(Token::If),
                        "else" => Ok(Token::Else),
                        "set" => Ok(Token::Set),
                        "while" => Ok(Token::While),
                        _ => Ok(Token::Identifier(word)),
                    }
                }
                '0'..='9' | '.' => {
                    let word = chars
                        .take_while(|c| c.is_numeric() || c == &'.')
                        .collect::<String>();
                    self.column += word.len();
                    // XXX: handle syntax error in number literals
                    Ok(Token::NumberLiteral)
                }
                ':' => Ok(Token::Colon),
                '\n' => {
                    self.line += 1;
                    self.column = 1;
                    return self.get_next_token(chars);
                }
                ' ' => {
                    self.column += 1;
                    return self.get_next_token(chars);
                }
                '\t' => {
                    self.column += 8;
                    return self.get_next_token(chars);
                }
                _ => Err(TokenError::InvalidToken),
            };
            self.column += 1;
            Some(tok_or_err)
        } else {
            None
        }
    }
}
