use std::hint::black_box;

use slang_solidity_v2::ast::visitor::{Visitor, accept_source_unit};
use slang_solidity_v2::ast::{Expression, Identifier};
use slang_solidity_v2::compilation::CompilationUnit;

pub struct Output {
    pub(crate) unit: CompilationUnit,

    pub(crate) resolved_references_count: usize,
    pub(crate) typed_expressions_count: usize,
}

// Kept out of line, so that Callgrind profiles of `queries` show it as an entry of its own.
#[inline(never)]
pub fn run(unit: CompilationUnit) -> Output {
    let AnalysisWalk {
        resolved_references_count,
        typed_expressions_count,
    } = walk(&unit);

    Output {
        unit,

        resolved_references_count,
        typed_expressions_count,
    }
}

pub fn walk(unit: &CompilationUnit) -> AnalysisWalk {
    let mut walk = AnalysisWalk::default();

    for file in unit.files() {
        accept_source_unit(&file.ast(), &mut walk);
    }

    walk
}

#[derive(Default)]
pub struct AnalysisWalk {
    resolved_references_count: usize,
    typed_expressions_count: usize,
}

impl Visitor<'_> for AnalysisWalk {
    fn visit_identifier(&mut self, node: &Identifier<'_>) {
        if black_box(node.resolve_to_definition()).is_some()
            || black_box(node.resolve_to_built_in()).is_some()
        {
            self.resolved_references_count += 1;
        }
    }

    fn enter_expression(&mut self, node: &Expression<'_>) -> bool {
        if black_box(node.get_type()).is_some() {
            self.typed_expressions_count += 1;
        }
        true
    }
}
