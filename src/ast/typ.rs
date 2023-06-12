use std::collections::HashMap;

use crate::ast::*;

#[derive(Debug, PartialEq, Clone)]
pub enum Type {
    Int,
    Float,
    Unit,
    Str,
    Custom(Identifier),
}

impl From<&str> for Type {
    fn from(value: &str) -> Self {
        match value {
            "int" => Type::Int,
            "float" => Type::Float,
            _ => Type::Custom(Identifier::from(value)),
        }
    }
}

#[derive(Debug)]
pub enum TypeError {
    InvalidBinaryOperator {
        operator: BinaryOperator,
        lht: Type,
        rht: Type,
    },
    BlockTypeDoesNotMatchFunctionType {
        function_name: String,
        function_type: Type,
        block_type: Type,
    },
    ReturnTypeDoesNotMatchFunctionType {
        function_name: String,
        function_type: Type,
        ret_type: Type,
    },
    UnknownIdentifier {
        identifier: String,
    },
}

#[derive(Default)]
pub struct TypeContext {
    pub function: Option<Identifier>,
    pub variables: HashMap<Identifier, Type>,
}

/// Trait for nodes which have a deducible type.
pub trait Typ {
    /// Try to resolve the type of the node.
    fn typ(&self, ctx: &mut TypeContext) -> Result<Type, TypeError>;
}

impl Typ for FunctionDefinition {
    fn typ(&self, ctx: &mut TypeContext) -> Result<Type, TypeError> {
        let func = self;

        let mut ctx = TypeContext {
            function: Some(func.name.clone()),
            ..Default::default()
        };
        for param in &func.parameters {
            ctx.variables.insert(param.name.clone(), param.typ.clone());
        }

        let body_type = &func.body.typ(&mut ctx)?;

        // If the return type is not specified, it is unit.
        let func_return_type = match &func.return_type {
            Some(typ) => typ,
            None => &Type::Unit,
        };

        // Check coherence with the body's type.
        if *func_return_type != *body_type {
            return Err(TypeError::BlockTypeDoesNotMatchFunctionType {
                function_name: func.name.clone(),
                function_type: func_return_type.clone(),
                block_type: body_type.clone(),
            })
        }

        // Check coherence with return statements.
        for statement in &func.body.statements {
            if let Statement::ReturnStatement(value) = statement {
                let ret_type = match value {
                    Some(expr) => expr.typ(&mut ctx)?,
                    None => Type::Unit,
                };
                if ret_type != *func_return_type {
                    return Err(TypeError::ReturnTypeDoesNotMatchFunctionType {
                        function_name: func.name.clone(),
                        function_type: func_return_type.clone(),
                        ret_type,
                    })
                }
            }
        }

        Ok(func_return_type.clone())
    }
}

impl Typ for Block {
    fn typ(&self, ctx: &mut TypeContext) -> Result<Type, TypeError> {
        // Check if there is an expression at the end of the block.
        if let Some(expr) = &self.value {
            expr.typ(ctx)
        } else {
            Ok(Type::Unit)
        }
    }
}

impl Typ for Expr {
    fn typ(&self, ctx: &mut TypeContext) -> Result<Type, TypeError> {
        match self {
            Expr::Identifier(identifier) => {
                if let Some(typ) = ctx.variables.get(identifier) {
                    Ok(typ.clone())
                } else {
                    Err(TypeError::UnknownIdentifier {
                        identifier: identifier.clone(),
                    })
                }
            }
            Expr::IntegerLiteral(_) => Ok(Type::Int),
            Expr::FloatLiteral(_) => Ok(Type::Float),
            Expr::BinaryExpression(lhs, op, rhs) => match op {
                BinaryOperator::Add
                | BinaryOperator::Sub
                | BinaryOperator::Mul
                | BinaryOperator::Div => {
                    let left_type = &lhs.typ(ctx)?;
                    let right_type = &rhs.typ(ctx)?;
                    match (left_type, right_type) {
                        (Type::Int, Type::Int) => Ok(Type::Int),
                        (Type::Float, Type::Int | Type::Float) => Ok(Type::Float),
                        (Type::Int, Type::Float) => Ok(Type::Float),
                        (_, _) => Err(TypeError::InvalidBinaryOperator {
                            operator: op.clone(),
                            lht: left_type.clone(),
                            rht: right_type.clone(),
                        }),
                    }
                }
            },
            Expr::StringLiteral(_) => Ok(Type::Str),
            Expr::Call(call) => {
                todo!("resolve call type using ctx");
            }
        }
    }
}
