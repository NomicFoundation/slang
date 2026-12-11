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
                items = [Token(name = Bar, definitions = [TokenDefinition(scanner = Atom("bar"))])],
                unrecognized_field = true
            )]
        )]
    )],
    built_ins = [BuiltInContext(
        name = Globals,
        scopes = [BuiltInScope(
            name = Global,
            definitions = [BuiltInDefinition(name = MyBuiltIn, spelling = "myBuiltIn")]
        )]
    )]
));

fn main() {}
