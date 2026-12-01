use std::sync::Arc;

use slang_solidity_v2_ast::{abi, ast};
use slang_solidity_v2_common::collections::{SortedMap, SortedSet};
use slang_solidity_v2_common::diagnostics::DiagnosticCollection;
use slang_solidity_v2_common::evm_targets::EvmTarget;
use slang_solidity_v2_common::files::FileId;
use slang_solidity_v2_common::versions::LanguageVersion;
use slang_solidity_v2_semantic::context::{SemanticContext, SemanticFile};

use super::file::InternalFile;
use super::{File, FileStruct};

pub struct CompilationUnit {
    language_version: LanguageVersion,
    evm_target: EvmTarget,
    files: SortedMap<FileId, Arc<InternalFile>>,
    semantic: Arc<SemanticContext>,
    diagnostics: DiagnosticCollection,
}

impl CompilationUnit {
    /// Assembles a unit from the outputs of the compilation pipeline. The
    /// public entry point is [`CompilationUnit::create`].
    pub(super) fn from_parts(
        language_version: LanguageVersion,
        evm_target: EvmTarget,
        files: Vec<InternalFile>,
        semantic: SemanticContext,
        diagnostics: DiagnosticCollection,
    ) -> Self {
        let files: SortedMap<FileId, Arc<InternalFile>> = files
            .into_iter()
            .map(|file| (file.id().clone(), Arc::new(file)))
            .collect();
        Self {
            language_version,
            evm_target,
            files,
            semantic: Arc::new(semantic),
            diagnostics,
        }
    }

    /// Returns the diagnostics collected during the compilation.
    pub fn diagnostics(&self) -> &DiagnosticCollection {
        &self.diagnostics
    }

    /// Returns the language version this compilation unit is configured for.
    pub fn language_version(&self) -> LanguageVersion {
        self.language_version
    }

    /// Returns the EVM target this compilation unit is configured for.
    pub fn evm_target(&self) -> EvmTarget {
        self.evm_target
    }

    pub fn files(&self) -> impl Iterator<Item = File> + '_ {
        self.files
            .values()
            .map(|internal_file| FileStruct::create(internal_file, &self.semantic))
    }

    /// Returns the file with the given ID, or `None` if it is not part of this compilation unit.
    pub fn file(&self, id: &FileId) -> Option<File> {
        self.files
            .get(id)
            .map(|internal_file| FileStruct::create(internal_file, &self.semantic))
    }

    /// Returns the given file together with every file it imports, directly or
    /// transitively, or `None` if the file is not part of this unit.
    pub fn compute_file_dependencies(&self, file_id: &FileId) -> Option<SortedSet<FileId>> {
        let file = self.files.get(file_id)?;

        let mut dependencies = SortedSet::from([file_id.clone()]);
        let mut pending = vec![file];

        while let Some(file) = pending.pop() {
            for imported_file_id in file.resolved_imports() {
                if !dependencies.insert(imported_file_id.clone()) {
                    continue;
                }

                if let Some(imported_file) = self.files.get(imported_file_id) {
                    pending.push(imported_file);
                }
            }
        }

        Some(dependencies)
    }

    pub fn all_definitions(&self) -> impl Iterator<Item = ast::Definition> + use<'_> {
        self.semantic.all_definitions().map(|definition| {
            ast::Definition::try_create(definition.node_id(), &self.semantic).unwrap()
        })
    }

    pub fn all_references(&self) -> impl Iterator<Item = ast::Reference> + use<'_> {
        self.semantic.all_references().map(|reference| {
            ast::Reference::try_create(&reference.identifier, &self.semantic).unwrap()
        })
    }

    pub fn find_contract_by_name<'a, 'b>(
        &'a self,
        name: &'b str,
    ) -> impl Iterator<Item = ast::ContractDefinition> + use<'a>
    where
        'b: 'a,
    {
        self.semantic
            .find_contract_by_name(name)
            .map(|contract| ast::create_contract_definition(&contract, &self.semantic))
    }

    /// Iterates over every contract definition in this compilation unit.
    pub fn all_contracts(&self) -> impl Iterator<Item = ast::ContractDefinition> + use<'_> {
        self.semantic
            .all_contracts()
            .map(|contract| ast::create_contract_definition(contract, &self.semantic))
    }

    /// Returns the ABIs of every contract, interface, and library in this
    /// compilation unit. A definition whose ABI cannot be computed is left out.
    pub fn compute_abi(&self) -> Vec<abi::ContractAbi> {
        self.files
            .values()
            .flat_map(|file| ast::create_source_unit(file.ir_root(), &self.semantic).compute_abi())
            .collect()
    }
}
