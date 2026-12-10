use std::sync::Arc;

use crate::ast::{Definition, InterfaceDefinition, LibraryDefinition, StructDefinition};
use crate::compilation::{CompilationUnit, FileId};
use crate::tests::support;
use crate::utils::LanguageVersion;

mod counter;

pub(super) use counter::Counter;

pub(super) struct FixtureFile {
    pub(crate) id: FileId,
    pub(crate) contents: &'static str,
}

#[macro_export]
macro_rules! define_fixture {
    // Recursive case: consume one file definition.
    (@accum [$($acc:expr),*] ; $name:ident ; $version:expr ; file : $k:literal, $v:expr $(, $($rest:tt)*)?) => {
        define_fixture!(
            @accum [$($acc,)* $crate::tests::fixtures::FixtureFile { id: $k.into(), contents: $v }] ;
            $name ;
            $version ;
            $($($rest)*)?);
    };

    // Base case: emit the declaration
    (@accum [$($acc:expr),*] ; $name:ident ; $version:expr ;) => {
        pub(crate) struct $name;

        impl $name {
            pub(crate) fn build_compilation_unit(
            ) -> std::sync::Arc<$crate::compilation::CompilationUnit> {
                let files = vec![$($acc),*];
                $crate::tests::fixtures::build_compilation_unit_from_fixture($version, &files)
            }
        }
    };

    // Entry point for a fixture that only compiles at a version other than
    // the latest.
    ($name:ident, language_version: $version:expr, $($rest:tt)*) => {
        define_fixture!(@accum [] ; $name ; $version ; $($rest)*);
    };

    // Entry point
    ($name:ident, $($rest:tt)*) => {
        define_fixture!(
            @accum [] ;
            $name ;
            $crate::utils::LanguageVersion::LATEST ;
            $($rest)*);
    };
}

pub(super) fn build_compilation_unit_from_fixture(
    language_version: LanguageVersion,
    files: &[FixtureFile],
) -> Arc<CompilationUnit> {
    let unit = support::compile_at(
        language_version,
        files.iter().map(|file| (file.id.clone(), file.contents)),
    );

    assert!(
        unit.diagnostics().is_empty(),
        "expected no diagnostics, but found: {:#?}",
        unit.diagnostics()
    );

    Arc::new(unit)
}

pub(super) fn find_interface<'a>(unit: &'a CompilationUnit, name: &str) -> InterfaceDefinition<'a> {
    unit.all_definitions()
        .filter_map(|definition| match definition {
            Definition::Interface(interface) => Some(interface),
            _ => None,
        })
        .find(|interface| interface.name().name() == name)
        .unwrap_or_else(|| panic!("interface `{name}` is declared"))
}

pub(super) fn find_library<'a>(unit: &'a CompilationUnit, name: &str) -> LibraryDefinition<'a> {
    unit.all_definitions()
        .filter_map(|definition| match definition {
            Definition::Library(library) => Some(library),
            _ => None,
        })
        .find(|library| library.name().name() == name)
        .unwrap_or_else(|| panic!("library `{name}` is declared"))
}

pub(super) fn find_struct<'a>(unit: &'a CompilationUnit, name: &str) -> StructDefinition<'a> {
    unit.all_definitions()
        .filter_map(|definition| match definition {
            Definition::Struct(struct_definition) => Some(struct_definition),
            _ => None,
        })
        .find(|struct_definition| struct_definition.name().name() == name)
        .unwrap_or_else(|| panic!("struct `{name}` is declared"))
}

// Fixture build tests

#[test]
fn test_build_counter_fixture() {
    let unit = Counter::build_compilation_unit();
    assert_eq!(3, unit.files().count());
}
