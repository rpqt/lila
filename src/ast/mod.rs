use std::path::Path;

pub mod typed;
pub mod untyped;

#[derive(Debug, PartialEq, Clone)]
pub enum BinaryOperator {
    Add,
    Sub,
    Mul,
    Div,
    Modulo,
    Equal,
    NotEqual,
}

#[derive(Debug, PartialEq, Clone)]
pub enum UnaryOperator {
}

pub type Identifier = String;

#[derive(Debug, PartialEq, Clone)]
pub struct ModulePath {
    components: Vec<String>,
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
