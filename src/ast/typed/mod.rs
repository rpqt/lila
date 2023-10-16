pub mod expr;

use crate::typing::Type;
use super::{untyped::Parameter, Identifier, Import};
use expr::Expr;

#[derive(Debug, PartialEq)]
pub enum Statement {
    DeclareStatement(Identifier, Box<Expr>),
    AssignStatement(Identifier, Box<Expr>),
    ReturnStatement(Option<Expr>),
    CallStatement(Box<Call>),
    UseStatement(Box<Import>),
    IfStatement(Box<Expr>, Box<Block>),
    WhileStatement(Box<Expr>, Box<Block>),
}

#[derive(Debug, PartialEq)]
pub struct Block {
    pub statements: Vec<Statement>,
    pub value: Option<Expr>,
    typ: Type,
}

impl Block {
    #[inline]
    pub fn typ(&self) -> Type {
        self.typ.clone()
    }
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
pub struct Call {
    pub callee: Box<Expr>,
    pub args: Vec<Expr>,
    pub typ: Type,
}

