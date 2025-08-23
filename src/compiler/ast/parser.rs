/*
    A simple recursive descent parser.

    Operates on a stream of tokens, with infinite lookahead.
*/

use crate::compiler::{
    ast::{ParserError, nodes::StatementNode},
    tokens::Token,
};

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

pub struct ParserTree {
    pub root: Vec<StatementNode>,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, current: 0 }
    }

    pub fn parse(&mut self) -> Result<ParserTree, ParserError> {
        Ok(ParserTree { root: vec![] })
    }
}
