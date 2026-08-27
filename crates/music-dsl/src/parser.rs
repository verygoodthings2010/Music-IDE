use crate::lexer::{Token, LexerError};
use crate::ast::{Statement, TrackStatement};

#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    UnexpectedEOF,
    UnexpectedToken(Token),
    LexerError(String),
}

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, current: 0 }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.current)
    }

    fn advance(&mut self) -> Option<&Token> {
        let token = self.tokens.get(self.current);
        self.current += 1;
        token
    }

    fn match_token(&mut self, expected: &Token) -> bool {
        if let Some(token) = self.peek() {
            if token == expected {
                self.advance();
                return true;
            }
        }
        false
    }

    pub fn parse(&mut self) -> Result<Vec<Statement>, ParseError> {
        let mut statements = Vec::new();
        
        while let Some(token) = self.peek() {
            if token == &Token::EOF {
                break;
            }
            statements.push(self.parse_statement()?);
        }
        
        Ok(statements)
    }

    fn parse_statement(&mut self) -> Result<Statement, ParseError> {
        let token = self.advance().ok_or(ParseError::UnexpectedEOF)?.clone();

        match token {
            Token::Identifier(ident) if ident == "tempo" => {
                let next = self.advance().ok_or(ParseError::UnexpectedEOF)?;
                if let Token::Number(val) = next {
                    Ok(Statement::Tempo(*val))
                } else {
                    Err(ParseError::UnexpectedToken(next.clone()))
                }
            }
            Token::Identifier(ident) if ident == "track" => {
                let next = self.advance().ok_or(ParseError::UnexpectedEOF)?;
                let name = if let Token::Identifier(n) = next {
                    n.clone()
                } else {
                    return Err(ParseError::UnexpectedToken(next.clone()));
                };

                if !self.match_token(&Token::LBrace) {
                    return Err(ParseError::UnexpectedToken(self.peek().unwrap().clone()));
                }

                let mut body = Vec::new();
                while let Some(tok) = self.peek() {
                    if tok == &Token::RBrace {
                        self.advance();
                        break;
                    }
                    if tok == &Token::EOF {
                        return Err(ParseError::UnexpectedEOF);
                    }
                    body.push(self.parse_track_statement()?);
                }

                Ok(Statement::Track { name, body })
            }
            _ => Err(ParseError::UnexpectedToken(token)),
        }
    }

    fn parse_track_statement(&mut self) -> Result<TrackStatement, ParseError> {
        let token = self.advance().ok_or(ParseError::UnexpectedEOF)?.clone();

        match token {
            Token::Identifier(ident) if ident == "chord" => {
                let name = self.expect_identifier()?;
                let duration = self.expect_identifier()?; // e.g. "1beat" (can be parsed as identifier by lexer)
                Ok(TrackStatement::Chord { name, duration })
            }
            Token::Identifier(ident) if ident == "note" => {
                let pitch = self.expect_identifier()?;
                let duration = self.expect_identifier()?;
                Ok(TrackStatement::Note { pitch, duration })
            }
            Token::Identifier(ident) if ident == "rest" => {
                let duration = self.expect_identifier()?;
                Ok(TrackStatement::Rest { duration })
            }
            _ => Err(ParseError::UnexpectedToken(token)),
        }
    }

    fn expect_identifier(&mut self) -> Result<String, ParseError> {
        let token = self.advance().ok_or(ParseError::UnexpectedEOF)?;
        if let Token::Identifier(ident) = token {
            Ok(ident.clone())
        } else if let Token::Number(num) = token {
             // Fallback just in case they typed "120" instead of "1beat" or something
             Ok(num.to_string())
        } else {
            Err(ParseError::UnexpectedToken(token.clone()))
        }
    }
}
