use crate::ast::{
    typed::{Block, Call},
    BinaryOperator, UnaryOperator,
};
use crate::typing::Type;
impl Expr {
    pub fn typ(&self) -> &Type {
        match self {
            Expr::BinaryExpression { lhs, op, rhs, typ } => &typ.unwrap(),
            Expr::UnaryExpression { op, inner } => inner.typ(), // XXX: problems will arise here
            Expr::Variable { name, typ } => &typ.unwrap(),
            Expr::Call { call, typ } => &typ.unwrap(),
            Expr::Block { block, typ } => &typ.unwrap(),
            Expr::IfExpr {
                cond,
                then_body,
                else_body,
                typ,
            } => &typ.unwrap(),
            Expr::UnitLiteral => &Type::Unit,
            Expr::BooleanLiteral(_) => &Type::Bool,
            Expr::IntegerLiteral(_) => &Type::Int,
            Expr::FloatLiteral(_) => &Type::Float,
            Expr::StringLiteral(_) => &Type::Str,
        }
    }
}
