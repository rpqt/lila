use crate::ast::SourceId;
use ariadne::FileCache;

pub struct SourceCache {
    pub paths: Vec<std::path::PathBuf>,
    pub file_cache: FileCache,
}

impl ariadne::Cache<SourceId> for SourceCache {
    type Storage = String;

    fn fetch(
        &mut self,
        id: &SourceId,
    ) -> Result<&ariadne::Source<Self::Storage>, Box<dyn std::fmt::Debug + '_>> {
        self.file_cache.fetch(&self.paths[*id as usize])
    }

    fn display<'a>(&self, id: &'a SourceId) -> Option<Box<dyn std::fmt::Display + 'a>> {
        Some(Box::new(format!("{}", self.paths[*id as usize].display())))
    }
}
