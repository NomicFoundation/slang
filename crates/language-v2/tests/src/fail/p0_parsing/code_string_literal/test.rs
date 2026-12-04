#![allow(unused_crate_dependencies)]

language_v2_macros::compile!(Language(
    name = Foo,
    root_item = Bar,
    versions = ["1.0.0"],
    evm_targets = [Cancun],
    contexts = [LexicalContext(
        name = Foo,
        sections = [Section(
            title = "S",
            topics = [Topic(
                title = "T",
                items = [
                    Struct(
                        name = Bar,
                        fields = (baz = Required(Baz)),
                        parser_options = ParserOptions(inline = false, verbatim = "raw string not accepted")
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
