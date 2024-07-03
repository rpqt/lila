mod backend;
mod tests;

use crate::ast::{Module, ModulePath, SourceId};

pub trait Parser: Default {
    fn parse_file(&mut self, path: &std::path::Path, id: SourceId) -> anyhow::Result<Module>;

    fn parse_as_module(
        &mut self,
        source: &str,
        path: ModulePath,
        id: SourceId,
    ) -> anyhow::Result<Module>;
}

pub use self::backend::pest::Parser as PestParser;
pub use PestParser as DefaultParser;
