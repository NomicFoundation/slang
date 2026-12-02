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
                items = [
                    Precedence(
                        name = Expression,
                        precedence_expressions = [PrecedenceExpression(
                            name = Foo,
                            operators = [
                                PrecedenceOperator(
                                    model = BinaryLeftAssociative,
                                    fields = (operator = Required(Baz1))
                                ),
                                PrecedenceOperator(
                                    model = Prefix,
                                    fields = (operator = Required(Baz1))
                                )
                            ]
                        )],
                        primary_expressions = [PrimaryExpression(reference = Baz1)]
                    ),
                    Token(name = Baz1, definitions = [TokenDefinition(scanner = Atom("baz1"))])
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
