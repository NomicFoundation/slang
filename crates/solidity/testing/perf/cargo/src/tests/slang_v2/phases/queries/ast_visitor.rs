use slang_solidity_v2::ast::Identifier;
use slang_solidity_v2::ast::visitor::{Visitor, accept_source_unit};
use slang_solidity_v2::compilation::CompilationUnit;

pub struct Output {
    pub(crate) unit: CompilationUnit,
    pub(crate) identifier_count: usize,
}

// Kept out of line, so that Callgrind profiles of `queries` show it as an entry of its own.
#[inline(never)]
pub fn run(unit: CompilationUnit) -> Output {
    let NodeWalk { identifier_count } = walk(&unit);

    Output {
        unit,
        identifier_count,
    }
}

pub fn walk(unit: &CompilationUnit) -> NodeWalk {
    let mut walk = NodeWalk::default();

    for file in unit.files() {
        accept_source_unit(&file.ast(), &mut walk);
    }

    walk
}

#[derive(Default)]
pub struct NodeWalk {
    identifier_count: usize,
}

impl Visitor<'_> for NodeWalk {
    fn visit_identifier(&mut self, _node: &Identifier<'_>) {
        self.identifier_count += 1;
    }
}
