use std::fmt::Debug;

use crate::{BinaryOperator, Identifier, ModulePath, Span, Type, UnaryOperator};

#[derive(Debug, PartialEq)]
pub struct TypeError {
    pub file: Option<std::path::PathBuf>,
    pub module: ModulePath,
    pub function: Option<String>,
    pub kind: TypeErrorKind,
}

#[derive(PartialEq, Debug)]
pub struct TypeAndSpan {
    pub ty: Type,
    pub span: Span,
}

#[derive(PartialEq, Debug)]
pub struct BinOpAndSpan {
    pub op: BinaryOperator,
    pub span: Span,
}

#[derive(Debug, PartialEq)]
pub enum TypeErrorKind {
    InvalidBinaryOperator {
        operator: BinOpAndSpan,
        lhs: TypeAndSpan,
        rhs: TypeAndSpan,
    },
    BlockTypeDoesNotMatchFunctionType {
        block_type: Type,
    },
    ReturnTypeDoesNotMatchFunctionType {
        return_expr: Option<TypeAndSpan>,
        return_stmt: TypeAndSpan,
    },
    UnknownIdentifier {
        identifier: String,
    },
    AssignmentMismatch {
        lht: Type,
        rht: Type,
    },
    AssignUndeclared,
    VariableRedeclaration,
    UnknownFunctionCalled(Identifier),
    WrongFunctionArguments,
    ConditionIsNotBool,
    IfElseMismatch,
    InvalidUnaryOperator {
        operator: UnaryOperator,
        inner: Type,
    },
}
