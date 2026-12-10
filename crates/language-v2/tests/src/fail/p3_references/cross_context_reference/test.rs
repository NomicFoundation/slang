#![allow(unused_crate_dependencies)]

language_v2_macros::compile!(Language(
    name = Foo,
    root_item = One,
    versions = ["1.0.0"],
    evm_targets = [Cancun],
    contexts = [
        LexicalContext(
            name = ContextA,
            sections = [Section(
                title = "Section One",
                topics = [Topic(
                    title = "Topic One",
                    items = [
                        Struct(name = One, fields = (field_1 = Required(Two))),
                        Token(name = Two, definitions = [TokenDefinition(scanner = Atom("two"))])
                    ]
                )]
            )]
        ),
        LexicalContext(
            name = ContextB,
            sections = [Section(
                title = "Section Two",
                topics = [Topic(
                    title = "Topic Two",
                    items = [
                        Struct(name = Three, fields = (field_1 = Required(Two))),
                        Token(name = Four, definitions = [TokenDefinition(scanner = Atom("four"))])
                    ]
                )]
            )]
        )
    ],
    built_ins = [BuiltInContext(
        name = Globals,
        scopes = [BuiltInScope(
            name = Global,
            definitions = [BuiltInDefinition(name = MyBuiltIn, spelling = "myBuiltIn")]
        )]
    )]
));

fn main() {}
