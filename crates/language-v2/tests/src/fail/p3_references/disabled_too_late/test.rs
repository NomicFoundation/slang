#![allow(unused_crate_dependencies)]

language_v2_macros::compile!(Language(
    name = Foo,
    root_item = One,
    versions = ["1.0.0", "2.0.0", "3.0.0", "4.0.0", "5.0.0"],
    evm_targets = [Cancun],
    contexts = [LexicalContext(
        name = Foo,
        sections = [Section(
            title = "Section One",
            topics = [Topic(
                title = "Topic One",
                items = [
                    Struct(
                        name = One,
                        fields = (
                            field_1 = Optional(
                                reference = Two,
                                enabled = Range(from = "2.0.0", till = "3.0.0")
                            ),
                            field_2 = Optional(reference = Three)
                        )
                    ),
                    Struct(
                        name = Two,
                        enabled = Range(from = "2.0.0", till = "3.0.0"),
                        fields = (field_1 = Optional(reference = Three, enabled = Till("4.0.0")))
                    ),
                    Token(name = Three, definitions = [TokenDefinition(scanner = Atom("three"))])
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
