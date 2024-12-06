mod backend;
mod tests;

use crate::ast::{Module, ModulePath, SourceId};

pub trait Parser: Default {
    fn parse_file(&mut self, path: &std::path::Path, id: SourceId) -> anyhow::Result<Module> {
        let source = std::fs::read_to_string(path)?;
        let module_path = ModulePath::from(path);
        let mut module = self.parse_as_module(&source, module_path, id)?;
        module.file = Some(path.to_owned());
        Ok(module)
    }

    fn parse_as_module(
        &mut self,
        source: &str,
        path: ModulePath,
        id: SourceId,
    ) -> anyhow::Result<Module>;
}

#[cfg(feature = "pest")]
pub use self::backend::pest::Parser as DefaultParser;

#[cfg(feature = "tree-sitter")]
pub use self::backend::tree_sitter::Parser as DefaultParser;
