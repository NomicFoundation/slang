#![allow(unused_crate_dependencies)]

language_v2_macros::compile!(Language(
    name = Foo,
    root_item = One,
    versions = ["1.0.0", "2.0.0", "3.0.0"],
    evm_targets = [Cancun],
    contexts = [LexicalContext(
        name = Foo,
        sections = [Section(
            title = "Section One",
            topics = [Topic(
                title = "Topic One",
                items = [Token(name = One, definitions = [TokenDefinition(scanner = Atom("one"))])]
            )]
        )]
    )],
    built_ins = [BuiltInContext(
        name = Globals,
        scopes = [BuiltInScope(
            name = Global,
            definitions = [BuiltInSymbol(name = MyBuiltIn, symbol = "myBuiltIn")]
        )],
        reserved_names = [ReservedName(symbol = "reserved", enabled = Never)]
    )]
));

fn main() {}
