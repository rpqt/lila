use crate::ast::*;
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
    Identifier {
        name: String,
        typ: Type,
    },
    Call(Box<Call>),
    Block(Box<Block>),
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

impl Block {
    #[inline]
    pub fn ty(&self) -> Type {
        // XXX: Cloning may be expensive -> TypeId?
        self.typ.clone()
    }
}

impl Expr {
    pub fn ty(&self) -> Type {
        match self {
            Expr::BinaryExpression {
                lhs: _,
                op: _,
                rhs: _,
                typ,
            } => typ.clone(),
            Expr::UnaryExpression { op: _, inner } => inner.ty(), // XXX: problems will arise here
            Expr::Identifier { name: _, typ } => typ.clone(),
            Expr::Call(call) => call.typ.clone(),
            Expr::Block(block) => block.typ.clone(),
            Expr::IfExpr {
                cond: _,
                then_body: _,
                else_body: _,
                typ,
            } => typ.clone(),
            Expr::UnitLiteral => Type::Unit,
            Expr::BooleanLiteral(_) => Type::Bool,
            Expr::IntegerLiteral(_) => Type::Int,
            Expr::FloatLiteral(_) => Type::Float,
            Expr::StringLiteral(_) => Type::Str,
        }
    }
}
