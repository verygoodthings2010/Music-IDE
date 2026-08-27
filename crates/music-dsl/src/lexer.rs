#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Identifier(String),
    Number(u32),
    LBrace,
    RBrace,
    EOF,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LexerError(pub String);

pub struct Lexer<'a> {
    input: &'a str,
    chars: std::iter::Peekable<std::str::Chars<'a>>,
    current_pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            input,
            chars: input.chars().peekable(),
            current_pos: 0,
        }
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.chars.next();
        if let Some(ch) = c {
            self.current_pos += ch.len_utf8();
        }
        c
    }

    fn peek(&mut self) -> Option<&char> {
        self.chars.peek()
    }

    fn skip_whitespace(&mut self) {
        while let Some(&c) = self.peek() {
            if c.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    pub fn next_token(&mut self) -> Result<Token, LexerError> {
        self.skip_whitespace();

        let c = match self.peek() {
            Some(&c) => c,
            None => return Ok(Token::EOF),
        };

        match c {
            '{' => {
                self.advance();
                Ok(Token::LBrace)
            }
            '}' => {
                self.advance();
                Ok(Token::RBrace)
            }
            '0'..='9' => {
                // Could be just a number, or start of something like 1beat
                let mut num_str = String::new();
                while let Some(&ch) = self.peek() {
                    if ch.is_ascii_digit() {
                        num_str.push(ch);
                        self.advance();
                    } else if ch.is_alphabetic() {
                        // It's a blended identifier like "1beat"
                        while let Some(&ch) = self.peek() {
                            if ch.is_alphanumeric() || ch == '_' {
                                num_str.push(ch);
                                self.advance();
                            } else {
                                break;
                            }
                        }
                        return Ok(Token::Identifier(num_str));
                    } else {
                        break;
                    }
                }
                if let Ok(num) = num_str.parse::<u32>() {
                    Ok(Token::Number(num))
                } else {
                    Ok(Token::Identifier(num_str)) // Fallback
                }
            }
            c if c.is_alphabetic() || c == '_' => {
                let mut ident = String::new();
                while let Some(&ch) = self.peek() {
                    if ch.is_alphanumeric() || ch == '_' || ch == '#' {
                        ident.push(ch);
                        self.advance();
                    } else {
                        break;
                    }
                }
                Ok(Token::Identifier(ident))
            }
            _ => {
                let err_char = self.advance().unwrap();
                Err(LexerError(format!("Unexpected character: {}", err_char)))
            }
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, LexerError> {
        let mut tokens = Vec::new();
        loop {
            let token = self.next_token()?;
            if token == Token::EOF {
                tokens.push(Token::EOF);
                break;
            }
            tokens.push(token);
        }
        Ok(tokens)
    }
}
