pub mod expr;
pub mod module;

use std::path::Path;

pub use crate::ast::expr::{BinaryOperator, Expr};
use crate::ast::module::*;
use crate::typing::Type;

pub type Identifier = String;

// XXX: Is this enum actually useful? Is 3:30 AM btw
#[derive(Debug, PartialEq)]
pub enum Ast {
    Module(Module),
}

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
    UseStatement(ModulePath),
    IfStatement(Expr, Block),
    WhileStatement(Box<Expr>, Box<Block>),
}

#[derive(Debug, PartialEq)]
pub struct Call {
    pub callee: Expr,
    pub args: Vec<Expr>,
}

#[derive(Debug, PartialEq)]
pub struct Parameter {
    pub name: Identifier,
    pub typ: Type,
}

