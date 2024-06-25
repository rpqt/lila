pub mod expr;

pub use expr::Expr;

use crate::typing::Type;
use std::path::Path;

#[derive(Debug, PartialEq, Clone)]
pub enum BinaryOperator {
    // Logic
    And,
    Or,
    // Arithmetic
    Add,
    Sub,
    Mul,
    Div,
    Modulo,
    Equal,
    NotEqual,
}

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum UnaryOperator {
    Not,
}

pub type Identifier = String;

#[derive(Debug, PartialEq)]
pub struct Location {
    pub line_col: (usize, usize),
}

#[derive(Debug, PartialEq, Clone, Default)]
pub struct ModulePath {
    components: Vec<String>,
}

impl ModulePath {
    pub fn concat(lhs: &ModulePath, rhs: &ModulePath) -> ModulePath {
        ModulePath {
            components: Vec::from_iter(
                lhs.components
                    .iter()
                    .chain(rhs.components.iter())
                    .map(Clone::clone),
            ),
        }
    }
}

impl std::fmt::Display for ModulePath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}", self.components.join("::")))
    }
}

impl From<&Path> for ModulePath {
    fn from(path: &Path) -> Self {
        let meta = std::fs::metadata(path).unwrap();
        ModulePath {
            components: path
                .components()
                .map(|component| match component {
                    std::path::Component::Normal(n) => {
                        if meta.is_file() {
                            n.to_str().unwrap().split(".").nth(0).unwrap().to_string()
                        } else if meta.is_dir() {
                            n.to_str().unwrap().to_string()
                        } else {
                            // XXX: symlinks?
                            unreachable!()
                        }
                    }
                    _ => unreachable!(),
                })
                .collect(),
        }
    }
}

impl From<&str> for ModulePath {
    fn from(string: &str) -> Self {
        ModulePath {
            components: string.split("::").map(|c| c.to_string()).collect(),
        }
    }
}

#[derive(Eq, PartialEq, Debug)]
pub struct Import(pub String);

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
    pub typ: Type,
}

impl Block {
    pub fn empty() -> Block {
        Block {
            typ: Type::Unit,
            statements: Vec::with_capacity(0),
            value: None,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Definition {
    FunctionDefinition(FunctionDefinition),
}

#[derive(Debug, PartialEq)]
pub struct FunctionDefinition {
    pub name: Identifier,
    pub parameters: Vec<Parameter>,
    pub return_type: Option<Type>,
    pub body: Box<Block>,
    pub location: Location,
}

#[derive(Debug, PartialEq, Default)]
pub struct Module {
    pub file: Option<std::path::PathBuf>,
    pub path: ModulePath,
    pub functions: Vec<FunctionDefinition>,
    pub imports: Vec<Import>,
}

impl Module {
    pub fn new(path: ModulePath) -> Self {
        Self {
            path,
            ..Default::default()
        }
    }

    pub fn full_func_path(&self, func: usize) -> ModulePath {
        ModulePath::concat(
            &self.path,
            &ModulePath::from(self.functions[func].name.as_str()),
        )
    }
}

#[derive(Debug, PartialEq)]
pub struct Call {
    pub callee: Box<Expr>,
    pub args: Vec<Expr>,
    pub typ: Type,
}

#[derive(Debug, PartialEq)]
pub struct Parameter {
    pub name: Identifier,
    pub typ: Type,
}
