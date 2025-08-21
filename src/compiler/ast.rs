#[derive(Debug, Clone, PartialEq)]
pub enum Atom {
    Literal(Literal),
    Identifier(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Integer(i64),
    Float(f64),
    String(String),
    Boolean(bool),
    Char(char),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Operator {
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
pub struct OpExpr {
    pub op: Operator,
    pub args: Vec<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    OpExpr(OpExpr),
    Atom(Atom),
}
