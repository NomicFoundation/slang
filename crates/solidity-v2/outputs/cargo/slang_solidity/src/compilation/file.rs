use slang_solidity_v2_common::collections::Map;
use slang_solidity_v2_common::files::FileId;
use slang_solidity_v2_common::nodes::NodeId;
use slang_solidity_v2_ir::ir;
use slang_solidity_v2_semantic::context::{SemanticContext, SemanticFile};

use crate::ast;

pub(crate) struct InternalFile {
    id: FileId,
    ir_root: ir::SourceUnit,
    resolved_imports: Map<NodeId, FileId>,
}

impl InternalFile {
    pub(crate) fn new(id: FileId, ir_root: ir::SourceUnit) -> Self {
        Self {
            id,
            ir_root,
            resolved_imports: Map::default(),
        }
    }

    pub(crate) fn add_resolved_import(&mut self, node_id: NodeId, target_file_id: FileId) {
        self.resolved_imports.insert(node_id, target_file_id);
    }

    pub(crate) fn resolved_imports(&self) -> impl Iterator<Item = &FileId> {
        self.resolved_imports.values()
    }
}

impl SemanticFile for InternalFile {
    fn id(&self) -> &FileId {
        &self.id
    }

    fn ir_root(&self) -> &ir::SourceUnit {
        &self.ir_root
    }

    fn resolved_import_by_node_id(&self, node_id: NodeId) -> Option<&FileId> {
        self.resolved_imports.get(&node_id)
    }
}

/// A view over one file of a [`CompilationUnit`](super::CompilationUnit), which it borrows from.
#[derive(Clone, Copy)]
pub struct FileStruct<'a> {
    file: &'a InternalFile,
    semantic: &'a SemanticContext,
}

pub type File<'a> = FileStruct<'a>;

impl<'a> FileStruct<'a> {
    pub(crate) fn create(file: &'a InternalFile, semantic: &'a SemanticContext) -> File<'a> {
        Self { file, semantic }
    }

    pub fn id(&self) -> &'a FileId {
        &self.file.id
    }

    pub fn ast(&self) -> ast::SourceUnit<'a> {
        ast::SourceUnit::create(&self.file.ir_root, self.semantic)
    }

    #[cfg(test)]
    pub(crate) fn ir_root(&self) -> &'a ir::SourceUnit {
        &self.file.ir_root
    }
}
