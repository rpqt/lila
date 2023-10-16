pub mod expr;
pub mod module;

use std::path::Path;

pub use crate::ast::untyped::expr::Expr;
pub use crate::ast::*;
// TODO: remove all usage of 'Type' in the untyped ast
// (for now it is assumed that anything that parses
// is a Type, but the checking should be done in the typing
// phase)
use crate::typing::Type;

#[derive(Debug, PartialEq)]
pub enum Definition {
    FunctionDefinition(FunctionDefinition),
    //StructDefinition(StructDefinition),
}

#[derive(Debug, PartialEq)]
pub struct Location {
    pub file: Box<Path>,
}

#[derive(Debug, PartialEq)]
pub struct FunctionDefinition {
    pub name: Identifier,
    pub parameters: Vec<Parameter>,
    pub return_type: Option<Type>,
    pub body: Box<Block>,
    pub line_col: (usize, usize),
}

#[derive(Debug, PartialEq)]
pub struct Block {
    pub statements: Vec<Statement>,
    pub value: Option<Expr>,
}

#[derive(Debug, PartialEq)]
pub enum Statement {
    DeclareStatement(Identifier, Expr),
    AssignStatement(Identifier, Expr),
    ReturnStatement(Option<Expr>),
    CallStatement(Call),
    UseStatement(Import),
    IfStatement(Expr, Block),
    WhileStatement(Box<Expr>, Box<Block>),
}

#[derive(Debug, PartialEq)]
pub struct Call {
    pub callee: Box<Expr>,
    pub args: Vec<Expr>,
}

#[derive(Debug, PartialEq)]
pub struct Parameter {
    pub name: Identifier,
    pub typ: Type,
}
