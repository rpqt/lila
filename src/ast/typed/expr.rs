use crate::ast::{
    typed::{Block, Call},
    BinaryOperator, UnaryOperator,
};
use crate::typing::Type;

#[derive(Debug, PartialEq)]
pub enum Expr {
    BinaryExpression {
        lhs: Box<Expr>,
        op: BinaryOperator,
        rhs: Box<Expr>,
        typ: Type,
    },
    UnaryExpression {
        op: UnaryOperator,
        inner: Box<Expr>,
    },
    Variable {
        name: String,
        typ: Type,
    },
    Call {
        call: Box<Call>,
        typ: Type,
    },
    Block {
        block: Box<Block>,
        typ: Type,
    },
    /// Last field is either Expr::Block or Expr::IfExpr
    IfExpr {
        cond: Box<Expr>,
        then_body: Box<Block>,
        else_body: Box<Expr>,
        typ: Type,
    },
    // Literals
    UnitLiteral,
    BooleanLiteral(bool),
    IntegerLiteral(i64),
    FloatLiteral(f64),
    StringLiteral(String),
}

impl Expr {
    pub fn typ(&self) -> &Type {
        match self {
            Expr::BinaryExpression { lhs, op, rhs, typ } => typ,
            Expr::UnaryExpression { op, inner } => inner.typ(), // XXX: problems will arise here
            Expr::Variable { name, typ } => typ,
            Expr::Call { call, typ } => typ,
            Expr::Block { block, typ } => typ,
            Expr::IfExpr {
                cond,
                then_body,
                else_body,
                typ,
            } => typ,
            Expr::UnitLiteral => &Type::Unit,
            Expr::BooleanLiteral(_) => &Type::Bool,
            Expr::IntegerLiteral(_) => &Type::Int,
            Expr::FloatLiteral(_) => &Type::Float,
            Expr::StringLiteral(_) => &Type::Str,
        }
    }
}
