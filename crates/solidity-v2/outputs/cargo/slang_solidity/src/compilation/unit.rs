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
    files: SortedMap<FileId, InternalFile>,
    semantic: SemanticContext,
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
        let files: SortedMap<FileId, InternalFile> = files
            .into_iter()
            .map(|file| (file.id().clone(), file))
            .collect();
        Self {
            language_version,
            evm_target,
            files,
            semantic,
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

    pub fn files(&self) -> impl Iterator<Item = File<'_>> + '_ {
        self.files
            .values()
            .map(|internal_file| FileStruct::create(internal_file, &self.semantic))
    }

    pub fn file(&self, id: &FileId) -> Option<File<'_>> {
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

    pub fn all_definitions(&self) -> impl Iterator<Item = ast::Definition<'_>> + use<'_> {
        self.semantic
            .all_definitions()
            .map(|definition| ast::Definition::create(definition, &self.semantic))
    }

    pub fn all_references(&self) -> impl Iterator<Item = ast::Reference<'_>> + use<'_> {
        self.semantic.all_references().map(|reference| {
            ast::Reference::try_create(&reference.identifier, &self.semantic).unwrap()
        })
    }

    pub fn find_contract_by_name<'a, 'b>(
        &'a self,
        name: &'b str,
    ) -> impl Iterator<Item = ast::ContractDefinition<'a>> + use<'a, 'b> {
        self.semantic
            .find_contract_by_name(name)
            .map(|contract| ast::ContractDefinition::create(contract, &self.semantic))
    }

    /// Iterates over every contract definition in this compilation unit.
    pub fn all_contracts(&self) -> impl Iterator<Item = ast::ContractDefinition<'_>> + use<'_> {
        self.semantic
            .all_contracts()
            .map(|contract| ast::ContractDefinition::create(contract, &self.semantic))
    }

    /// Returns the ABIs of every contract, interface, and library in this
    /// compilation unit. A definition whose ABI cannot be computed is left out.
    pub fn compute_abi(&self) -> Vec<abi::ContractAbi<'_>> {
        self.files
            .values()
            .flat_map(|file| ast::SourceUnit::create(file.ir_root(), &self.semantic).compute_abi())
            .collect()
    }
}
