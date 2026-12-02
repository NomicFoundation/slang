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
    built_ins = [BuiltInContext(
        name = Foo,
        scopes = [
            BuiltInScope(
                name = ScopeOne,
                definitions = [BuiltInSymbol(name = Baz, symbol = "baz")]
            ),
            BuiltInScope(
                name = ScopeTwo,
                definitions = [BuiltInFunction(name = Baz, symbol = "baz", arity = Variadic)]
            )
        ]
    )]
));

fn main() {}
