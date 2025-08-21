use std::{collections::HashSet, fmt::Display, io};

extern crate lazy_static;

use colored::Colorize;
use lazy_static::lazy_static;
use log::debug;
use thiserror::Error;

#[macro_export]
macro_rules! create_punctuation_kind {
    (Separator) => {
        $crate::PunctuationKind::Separator
    };
    (Open $depth:expr) => {
        $crate::PunctuationKind::Open($depth)
    };
    (Close $depth:expr) => {
        $crate::PunctuationKind::Close($depth)
    };
}

#[macro_export]
macro_rules! tok {
    (EOF) => {
        $crate::TokenType::EOF
    };
    (Char $raw:tt) => {
        $crate::TokenType::Char($raw)
    };
    (Punct $raw:tt ($($inner:tt)+)) => {
        $crate::TokenType::Punctuation{ raw: $raw, kind: create_punctuation_kind!($($inner) +) }
    };
}

#[derive(Error, Debug)]
pub struct LexerErrorWithContext {
    error: LexerError,
    line: usize,
    col: usize,
}

impl Display for LexerErrorWithContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.col, self.error)
    }
}

#[derive(Error, Debug)]
pub enum LexerError {
    #[error("IO Error")]
    FileIO(#[from] io::Error),

    #[error("Was expecting {expected:}, found {found:}")]
    MissingExpectedSymbol {
        expected: &'static str,
        found: Token,
    },

    #[error("Can't create numeric literal due to invalid character ({invalid:}), we parsed {raw:}")]
    NumericLiteralInvalidChar { raw: String, invalid: char },

    #[error("Can't find opening symbol ({open:}) for {symbol:}")]
    MisbalancedSymbol { symbol: char, open: char },

    #[error("Unknown Symbol {symbol:}")]
    UnknownSymbol { symbol: String },
}

#[derive(Debug, PartialEq)]
pub enum NumericHint {
    Integer,
    FloatingPoint,
    Any,
}

impl Display for NumericHint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:}",
            match self {
                NumericHint::Integer => "Z",
                NumericHint::FloatingPoint => "R",
                NumericHint::Any => "?",
            }
        )
    }
}

#[derive(Debug, PartialEq)]
pub struct Token {
    pub kind: TokenType,
    pub line: usize,
    pub col: usize,
}

impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.kind)
    }
}

#[derive(Debug, PartialEq)]
pub enum TokenType {
    /** End of Token Stream */
    EOF,

    /** Punctuation like , ( [ */
    Punctuation {
        raw: char,
        kind: PunctuationKind,
    },

    /** Operators are 'actions' that you take on an entity i.e. '*', '->' */
    Operator(String),

    /** A sequence of characters */
    Identifier(String),

    /** A single character 'a' => unicode codepoint (32 bits). */
    Char(char),

    /**  */
    Numeric {
        raw: String,
        hint: NumericHint,
    },

    String(String),

    Terminal(String),
}

impl TokenType {
    pub fn to_string(&self) -> String {
        match self {
            TokenType::EOF => "EOF".to_string(),
            TokenType::Punctuation { raw, .. } => raw.to_string(),
            TokenType::Operator(op) => op.to_string(),
            TokenType::Identifier(id) => id.to_string(),
            TokenType::Char(c) => format!("{:}\t{:}", "Char".underline(), c),
            TokenType::Numeric { raw, .. } => raw.to_string(),
            TokenType::String(s) => s.to_string(),
            TokenType::Terminal(term) => term.to_string(),
        }
    }
}

impl Display for TokenType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:}",
            match self {
                TokenType::EOF => "EOF".to_string(),
                TokenType::Punctuation { raw, kind } => format!("{1:}\t{0:}", raw, kind),
                TokenType::Operator(op) => format!("{:}\t{:}", "Op".underline(), op),
                TokenType::Identifier(id) => format!("{:}\t{:}", "Ident".underline(), id),
                TokenType::Char(c) => format!("{:}\t{:}", "Char".underline(), c),
                TokenType::Numeric { raw, hint } =>
                    format!("{0:} {2:}\t{1:}", "Num".underline(), raw, hint),
                TokenType::String(s) => format!("{:}\t{:}", "Str".underline(), s),
                TokenType::Terminal(term) => format!("{:}\t{:}", "Term".underline(), term),
            }
        )
    }
}

#[derive(Debug, PartialEq)]
pub enum PunctuationKind {
    /** '(' and '[' */
    Open(BalancingDepthType),

    /** ')' and ']' */
    Close(BalancingDepthType),

    /** ',' and ';' */
    Separator,
}

impl Display for PunctuationKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:}",
            match self {
                PunctuationKind::Open(c) => format!("{0:} {1:}", "Open".underline(), c),
                PunctuationKind::Close(c) => format!("{0:} {1:}", "Close".underline(), c),
                PunctuationKind::Separator => format!("{0:}", "Sep".underline()),
            }
        )
    }
}

type BalancingDepthType = i32;

#[derive(Debug, Clone)]
pub struct Lexer<'a> {
    /** Human Readable positions in file */
    pub cur_line: usize,
    pub cur_col: usize,

    /** 'raw' format / offset within the file (in terms of 'codepoints') */
    pub codepoint_offset: usize,

    chars: std::iter::Peekable<std::str::Chars<'a>>,
    balancing_state: BalancingState,
}

#[derive(Debug, Clone)]
pub struct BalancingState {
    pub bracket: BalancingDepthType,
    pub brace: BalancingDepthType,
    pub paren: BalancingDepthType,
}

impl BalancingState {
    pub fn lookup_mut(&mut self, c: &char) -> &mut BalancingDepthType {
        match c {
            '{' => &mut self.brace,
            '}' => &mut self.brace,
            '[' => &mut self.bracket,
            ']' => &mut self.bracket,
            '(' => &mut self.paren,
            ')' => &mut self.paren,
            _ => panic!("Unexpected character"),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.bracket == 0 && self.brace == 0 && self.paren == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = (char, BalancingDepthType)> {
        let iter = vec![('{', self.brace), ('[', self.bracket), ('(', self.paren)];
        iter.into_iter()
    }
}

macro_rules! try_consume {
    ($self: tt, $($inner:tt),*) => {
        if let Some(c) = $self.chars.peek() {
            if try_consume!(impl c, $($inner),*) {
                let tmp = *c;
                $self.consume_char();
                Some(tmp)
            } else {
                None
            }
        } else {
            None
        }
    };

    // Implementation of try_consume, recursive macro
    (impl , ) => (false);
    (impl $c:tt, $item:tt) => (*$c == $item);
    (impl $c:tt, $item:tt, $($rest:tt),+) => (try_consume!(impl $c, $item) || try_consume!(impl $c, $($rest),*));
}

lazy_static! {
    static ref OPERATORS: HashSet<&'static str> = {
        let mut set = HashSet::new();
        // NOTE: we won't go matching for operators
        //       unless atleast the first char matches this set
        //       so we can't insert (> for example.
        // Probably could change this up a bit later.
        // not a concern right now :D.

        // assignment
        set.insert("+=");
        set.insert("-=");
        set.insert("*=");
        set.insert("/=");
        set.insert("%=");
        set.insert("=");

        // math
        set.insert("+");
        set.insert("-");
        set.insert("*");
        set.insert("/");
        set.insert("%");

        // Function def
        set.insert("->");

        // bitwise
        // set.insert("&");
        // set.insert("|");
        // set.insert("^");
        // set.insert("~");

        // comparisons
        set.insert(">");
        set.insert(">=");
        set.insert("<");
        set.insert("<=");
        set.insert("==");
        set.insert("!=");

        // logical comparisons
        set.insert("&&");
        set.insert("||");
        set.insert("!");

        set
    };

    static ref VALID_OP_STARTING_CHARS: HashSet<char> = {
        OPERATORS.iter()
            .filter_map(|x| x.chars().nth(0))
            .collect::<HashSet<char>>()
    };
}

impl<'a> Lexer<'a> {
    pub fn new(chars: &'a str) -> Lexer<'a> {
        Lexer {
            cur_col: 1,
            cur_line: 1,

            codepoint_offset: 0,

            chars: chars.chars().peekable(),
            balancing_state: BalancingState {
                bracket: 0,
                brace: 0,
                paren: 0,
            },
        }
    }

    pub fn map_balance(c: &char) -> char {
        match c {
            '}' => '{',
            '{' => '}',
            ']' => '[',
            '[' => ']',
            ')' => '(',
            '(' => ')',
            _ => panic!(
                "AHHHHH, why are you trying to map a balancing character that isn't a balancing character... :( please don't do this.  Thanks"
            ),
        }
    }

    fn push_symbol(&mut self, c: &char) -> BalancingDepthType {
        let v: &mut i32 = self.balancing_state.lookup_mut(&c);
        *v += 1;
        *v - 1
    }

    fn pop_symbol(&mut self, c: &char) -> Result<BalancingDepthType, LexerErrorWithContext> {
        let v: &mut i32 = self.balancing_state.lookup_mut(&Lexer::map_balance(&c));
        // when they drop the experimental feature to let 'let' happen with 'if' statements
        // in the year 3090 we can finally make this nice.
        if *v >= 1 {
            *v -= 1;
            Ok(*v)
        } else {
            Err(LexerErrorWithContext {
                error: LexerError::MisbalancedSymbol {
                    symbol: *c,
                    open: Lexer::map_balance(&c),
                },
                line: self.cur_line,
                col: self.cur_col,
            })
        }
    }

    fn parse_digits(
        &mut self,
        radix: u32,
        allow_empty: bool,
    ) -> Result<String, LexerErrorWithContext> {
        let mut raw = String::new();
        loop {
            match self.chars.peek() {
                None => {
                    break if allow_empty || raw.len() > 0 {
                        Ok(raw)
                    } else {
                        Err(LexerErrorWithContext {
                            error: LexerError::MissingExpectedSymbol {
                                expected: "0 - 9",
                                found: Token {
                                    kind: TokenType::EOF,
                                    line: self.cur_line,
                                    col: self.cur_col,
                                },
                            },
                            line: self.cur_line,
                            col: self.cur_col,
                        })
                    };
                }
                Some(c) if c.is_digit(radix) || (*c == '_' && raw.len() > 0) => {
                    raw.push(self.consume_char().unwrap())
                }
                Some(c) if !c.is_ascii_alphabetic() && *c != '_' => break Ok(raw),
                Some(c) => {
                    break Err(LexerErrorWithContext {
                        error: LexerError::NumericLiteralInvalidChar { raw, invalid: *c },
                        line: self.cur_line,
                        col: self.cur_col,
                    });
                }
            }
        }
    }

    fn parse_number(&mut self, start: char) -> Result<TokenType, LexerErrorWithContext> {
        let mut raw = start.to_string();
        let radix = 10;
        let mut hint = NumericHint::Integer;

        if start == '.' {
            raw += &self.parse_digits(radix, false)?;
            hint = NumericHint::FloatingPoint;
        } else if start.is_digit(radix) {
            raw += &self.parse_digits(radix, true)?;

            // TODO: Decide if we want to support 2. / 2.e92
            //       problem comes down to if 2.to_string() should work...
            if let Some(c) = try_consume!(self, '.') {
                raw.push(c);
                raw += &self.parse_digits(radix, false)?;
                hint = NumericHint::FloatingPoint;
            }
        } else {
            println!("Compiler Bug: We wouldn't expect this to hit");
            return Err(LexerErrorWithContext {
                error: LexerError::NumericLiteralInvalidChar {
                    raw,
                    invalid: start,
                },
                line: self.cur_line,
                col: self.cur_col,
            });
        }
        if let Some(c) = try_consume!(self, 'e', 'E') {
            hint = NumericHint::FloatingPoint;
            raw.push(c);
            if let Some(c) = try_consume!(self, '+', '-') {
                raw.push(c);
            }

            raw += &self.parse_digits(radix, false)?;
        }

        Ok(TokenType::Numeric { raw, hint })
    }

    fn parse_string(&mut self) -> Result<TokenType, LexerErrorWithContext> {
        let mut buf = String::new();

        loop {
            match self.consume_char() {
                Some('"') => break Ok(TokenType::String(buf)),
                Some(c) => buf.push(c),
                None => {
                    break Err(LexerErrorWithContext {
                        error: LexerError::MissingExpectedSymbol {
                            expected: "\"",
                            found: Token {
                                kind: TokenType::EOF,
                                line: self.cur_line,
                                col: self.cur_col,
                            },
                        },
                        line: self.cur_line,
                        col: self.cur_col,
                    });
                }
            }
        }
    }

    fn parse_ident_or_terminal(&mut self, start: char) -> TokenType {
        let mut buf = start.to_string();

        loop {
            match self.chars.peek() {
                Some(c) if c.is_ascii_alphabetic() || c.is_digit(10) || *c == '_' => {
                    buf.push(self.consume_char().unwrap())
                }
                _ => break self.tag_ident(buf),
            }
        }
    }

    fn tag_ident(&self, ident: String) -> TokenType {
        if match ident.as_ref() {
            "false" | "true" | "fn" | "if" | "case" | "where" | "else" => true,
            _ => false,
        } {
            TokenType::Terminal(ident)
        } else {
            TokenType::Identifier(ident)
        }
    }

    fn parse_op(&mut self, start: char) -> Result<TokenType, LexerErrorWithContext> {
        let mut buf = start.to_string();

        loop {
            match self.chars.peek() {
                Some(c) => {
                    let len = buf.len();
                    buf.push(*c);

                    if !OPERATORS.contains(&*buf) {
                        buf.remove(len);
                        break Ok(TokenType::Operator(buf));
                    } else {
                        self.consume_char();
                    }
                }
                None if OPERATORS.contains(&*buf) => break Ok(TokenType::Operator(buf)),
                None => {
                    break Err(LexerErrorWithContext {
                        error: LexerError::UnknownSymbol { symbol: buf },
                        line: self.cur_line,
                        col: self.cur_col,
                    });
                }
            }
        }
    }

    fn transform_to_type(&mut self, c: char) -> Result<Token, LexerErrorWithContext> {
        let start_line = self.cur_line;
        // -1 because we already have a char
        let start_col = self.cur_col - 1;

        debug!("Transforming char '{}' at {}:{}", c, start_line, start_col);

        match c {
            '(' | '[' | '{' => Ok(Token {
                kind: TokenType::Punctuation {
                    raw: c,
                    kind: PunctuationKind::Open(self.push_symbol(&c)),
                },
                line: start_line,
                col: start_col,
            }),
            ')' | ']' | '}' => Ok(Token {
                kind: TokenType::Punctuation {
                    raw: c,
                    kind: PunctuationKind::Close(self.pop_symbol(&c)?),
                },
                line: start_line,
                col: start_col,
            }),
            '0'..='9' => self.parse_number(c).map(|x| Token {
                kind: x,
                line: start_line,
                col: start_col,
            }),
            '.' if matches!(self.chars.peek(), Some('0'..='9')) => {
                self.parse_number(c).map(|x| Token {
                    kind: x,
                    line: start_line,
                    col: start_col,
                })
            }
            ';' | ',' | ':' | '.' => Ok(Token {
                kind: TokenType::Punctuation {
                    raw: c,
                    kind: PunctuationKind::Separator,
                },
                line: start_line,
                col: start_col,
            }),
            '"' => self.parse_string().map(|x| Token {
                kind: x,
                line: start_line,
                col: start_col,
            }),
            c if c.is_ascii_alphabetic() || c == '_' => Ok(Token {
                kind: self.parse_ident_or_terminal(c),
                line: start_line,
                col: start_col,
            }),
            c if VALID_OP_STARTING_CHARS.contains(&c) => self.parse_op(c).map(|x| Token {
                kind: x,
                line: start_line,
                col: start_col,
            }),
            _ => Err(LexerErrorWithContext {
                error: LexerError::UnknownSymbol {
                    symbol: c.to_string(),
                },
                line: self.cur_line,
                col: self.cur_col,
            }),
        }
    }

    fn consume_char(&mut self) -> Option<char> {
        match self.chars.next() {
            Some(c) => {
                self.cur_col += 1;
                if c == '\n' {
                    self.cur_line += 1;
                    self.cur_col = 1;
                }
                self.codepoint_offset += 1;
                Some(c)
            }
            None => None,
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.chars.peek() {
            // Comment check
            if *c == '#' {
                // Skip to end of line
                self.consume_char();
                while let Some(&next) = self.chars.peek() {
                    self.consume_char();
                    if next == '\n' {
                        break;
                    }
                }
                continue;
            }

            if !c.is_whitespace() {
                break;
            }

            self.consume_char();
        }
    }

    pub fn next_token(&mut self) -> Result<Token, LexerErrorWithContext> {
        self.skip_whitespace();

        if let Some(c) = self.consume_char() {
            self.transform_to_type(c)
        } else {
            Ok(Token {
                kind: TokenType::EOF,
                line: self.cur_line,
                col: self.cur_col,
            })
        }
    }

    pub fn collect_results(&mut self) -> (Vec<Token>, Vec<LexerErrorWithContext>) {
        let mut tokens = vec![];
        let mut errors = vec![];
        loop {
            match self.next_token() {
                Ok(Token {
                    kind: TokenType::EOF,
                    ..
                }) => break,
                Err(e) => errors.push(e),
                Ok(x) => tokens.push(x),
            }
        }

        // Check if we have any unbalanced symbols
        if !self.balancing_state.is_empty() {
            for (symbol, depth) in self.balancing_state.iter() {
                if depth > 0 {
                    errors.push(LexerErrorWithContext {
                        error: LexerError::MisbalancedSymbol {
                            symbol: symbol,
                            open: Lexer::map_balance(&symbol),
                        },
                        line: self.cur_line,
                        col: self.cur_col,
                    });
                }
            }
        }

        (tokens, errors)
    }
}
