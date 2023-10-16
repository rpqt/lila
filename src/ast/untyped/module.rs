use super::{Definition, ModulePath, Import};

#[derive(Debug, PartialEq)]
pub struct Module {
    pub file: Option<std::path::PathBuf>,
    pub path: ModulePath,
    pub definitions: Vec<Definition>,
    pub imports: Vec<Import>,
}

impl Module {
    pub fn new(path: ModulePath) -> Self {
        Module {
            path,
            file: None,
            definitions: vec![],
            imports: vec![],
        }
    }
}
