use inflector::Inflector;
use semver::{BuildMetadata, Prerelease, Version};
use slang_solidity_v2::compilation::{FileId, ImportResolver};
use slang_solidity_v2_common::diagnostics::kinds::compilation::UnresolvedImport;
use slang_solidity_v2_common::evm_targets::EvmTarget;
use slang_solidity_v2_common::versions::LanguageVersion;

use crate::dataset::SolidityProject;

pub fn parse_version(project: &SolidityProject) -> LanguageVersion {
    let mut version = Version::parse(&project.compiler_version).unwrap();
    version.pre = Prerelease::EMPTY;
    version.build = BuildMetadata::EMPTY;
    LanguageVersion::try_from(version).unwrap()
}

pub fn parse_evm_target(project: &SolidityProject) -> EvmTarget {
    EvmTarget::try_from(project.evm_version.to_pascal_case().as_str()).unwrap()
}

/// Every source of the project.
pub fn sources(project: &'static SolidityProject) -> impl Iterator<Item = (FileId, &'static str)> {
    project
        .sources
        .iter()
        .map(|(file_id, contents)| (FileId::from(file_id.as_str()), contents.as_str()))
}

/// Resolves the project's imports entirely from its in-memory metadata, so that
/// benchmarks never touch the filesystem.
pub struct ProjectImportResolver {
    pub project: &'static SolidityProject,
}

impl ImportResolver for ProjectImportResolver {
    fn resolve_import(
        &mut self,
        source_file_id: &FileId,
        import_path: &str,
    ) -> Result<FileId, UnresolvedImport> {
        self.project
            .import_resolver
            .resolve_import(source_file_id.as_str(), import_path)
            .map(FileId::from)
            .ok_or_else(|| UnresolvedImport {
                reason: format!("can't resolve '{import_path}' from '{source_file_id}'"),
            })
    }
}
