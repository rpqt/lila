use crate::ast::{
    untyped::{Block, Call},
    Identifier,
};

use crate::ast::*;

#[derive(Debug, PartialEq)]
pub enum Expr {
    UnitLiteral,
    BinaryExpression(Box<Expr>, BinaryOperator, Box<Expr>),
    Identifier(Identifier),
    Call(Box<Call>),
    // Literals
    BooleanLiteral(bool),
    IntegerLiteral(i64),
    FloatLiteral(f64),
    StringLiteral(String),
    Block(Box<Block>),
    /// Last field is either Expr::Block or Expr::IfExpr
    IfExpr(Box<Expr>, Box<Block>, Box<Expr>),
}
