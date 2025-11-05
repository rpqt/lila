pub mod error;

use crate::{FunctionDefinition, Identifier};
use std::fmt::Display;

#[derive(Debug, PartialEq, Clone)]
pub enum Type {
    /// Not a real type, used for parsing pass
    Undefined,
    Bool,
    Int,
    Float,
    Unit,
    Str,
    Function {
        params: Vec<Type>,
        returns: Box<Type>,
    },
    Custom(Identifier),
}

impl Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Type::Undefined => f.write_str("UNDEFINED"),
            Type::Bool => f.write_str("Bool"),
            Type::Int => f.write_str("Int"),
            Type::Float => f.write_str("Float"),
            Type::Unit => f.write_str("Unit"),
            Type::Str => f.write_str("Str"),
            Type::Custom(identifier) => f.write_str(identifier),
            Type::Function { params, returns } => {
                f.write_str("Fn(")?;
                for param in params {
                    f.write_fmt(format_args!("{param}, "))?;
                }
                f.write_str(") -> ")?;
                f.write_fmt(format_args!("{returns}"))
            }
        }
    }
}

impl From<&str> for Type {
    fn from(value: &str) -> Self {
        match value {
            "int" => Type::Int,
            "float" => Type::Float,
            "bool" => Type::Bool,
            _ => Type::Custom(Identifier::from(value)),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Signature(pub Vec<Type>, pub Type);

impl From<Signature> for Type {
    fn from(val: Signature) -> Self {
        Type::Function {
            params: val.0,
            returns: Box::new(val.1),
        }
    }
}

impl FunctionDefinition {
    pub fn signature(&self) -> Signature {
        let return_type = self.return_type.clone().unwrap_or(Type::Unit);
        let params_types = self.parameters.iter().map(|p| p.typ.clone()).collect();
        Signature(params_types, return_type)
    }
}
