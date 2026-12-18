#![allow(unused_crate_dependencies)]

language_v2_macros::compile!(Language(
    name = Foo,
    root_item = Bar,
    versions = ["1.0.0"],
    evm_targets = [Cancun],
    contexts = [LexicalContext(
        name = Foo,
        sections = [Section(
            title = "Section One",
            topics = [Topic(
                title = "Topic One",
                items = [Token(name = Bar, definitions = [TokenDefinition(scanner = Atom("bar"))])]
            )]
        )]
    )],
    built_ins = [
        BuiltInContext(
            name = ContextOne,
            scopes = [BuiltInScope(
                name = ScopeOne,
                definitions = [BuiltInSymbol(name = Baz, symbol = "baz")]
            )],
            reserved_names = [ReservedName(symbol = "qux"), ReservedName(symbol = "qux")]
        ),
        BuiltInContext(
            name = ContextTwo,
            scopes = [BuiltInScope(
                name = ScopeTwo,
                definitions = [BuiltInSymbol(name = Quux, symbol = "quux")]
            )],
            reserved_names = [ReservedName(symbol = "qux")]
        )
    ]
));

fn main() {}
