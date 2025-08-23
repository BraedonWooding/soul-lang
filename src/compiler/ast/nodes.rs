use crate::utils::interned_string::InternedString;

// TODO: AST size can result in performance gains, so we should
// likely try to optimize this quite a bit.

// Size: 8 bytes (+ discriminator)
#[derive(Debug, Clone, PartialEq)]
pub enum AtomNode {
    Integer(i64),
    Float(f64),
    // Box<str> purely to keep the size down to 8 bytes
    String(Box<str>),
    Boolean(bool),
    Char(char),
    Identifier(InternedString),
}

#[derive(Debug, Clone, PartialEq)]
pub enum OperatorKind {
    UnaryPlus,
    UnaryMinus,
    LogicalNegate,

    Multiply,
    Divide,
    Modulos,

    Plus,
    Minus,

    LessThan,
    GreaterThan,
    LessThanOrEqual,
    GreaterThanOrEqual,
    Equal,
    NotEqual,

    LogicalAnd,
    LogicalOr,

    Member,
    Call,
    Index,
}

// Potential improvement in future could be to use a more complex structure for operators
// I'm not really seeing the direct value atm.
#[derive(Debug, Clone, PartialEq)]
pub struct OpExprNode {
    pub op: OperatorKind,
    pub args: Vec<ExprNode>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprNode {
    OpExpr(OpExprNode),
    Atom(AtomNode),
    // Vec is a list of if/else blocks, the option is the else block
    IfExpr(Vec<(ExprNode, StatementNode)>, Option<Box<BlockNode>>),
    WhileExpr(Box<ExprNode>, Box<BlockNode>),
    // Not handling for loops yet
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlockNode {
    pub statements: Vec<StatementNode>,
    // The last expression in the block, if any
    // is used as the result of the block.
    pub expr: Option<Box<ExprNode>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StatementNode {
    Expr(ExprNode),
    // let {id} = {expr}
    VarDecl(InternedString, ExprNode),
    Break,
    Continue,
}
