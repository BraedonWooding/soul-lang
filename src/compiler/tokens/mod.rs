use colored::Colorize;
use std::fmt::Display;
use thiserror::Error;

pub mod lexer;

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
    FileIO(#[from] std::io::Error),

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
            TokenType::Char(c) => c.to_string(),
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

pub type BalancingDepthType = i32;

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
