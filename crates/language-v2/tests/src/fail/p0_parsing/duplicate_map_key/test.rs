#![allow(unused_crate_dependencies)]

language_v2_macros::compile!(Language(
    name = Foo,
    root_item = Bar,
    versions = ["1.0.0", "2.0.0", "3.0.0"],
    evm_targets = [Cancun],
    contexts = [LexicalContext(
        name = Foo,
        sections = [Section(
            title = "Section One",
            topics = [Topic(
                title = "Topic One",
                items = [
                    Struct(
                        name = Bar,
                        fields = (
                            field_1 = Required(Baz),
                            field_1 = Required(Baz),
                            field_3 = Required(Baz)
                        )
                    ),
                    Token(name = Baz, definitions = [TokenDefinition(scanner = Atom("baz"))])
                ]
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
