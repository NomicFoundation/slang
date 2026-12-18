use indexmap::IndexSet;
use language_v2_definition::model::{
    BuiltInArity, BuiltInContext, BuiltInDefinition, BuiltInFunction, BuiltInScope, BuiltInSymbol,
    Field, Item, Language, LexicalContext, Section, StructItem, TokenDefinition, TokenItem,
    TokenScanner, Topic,
};
use semver::Version;

language_v2_macros::compile!(Language(
    name = Tiny,
    root_item = Foo,
    versions = ["1.0.0", "2.0.0", "3.0.0"],
    evm_targets = [Cancun],
    contexts = [LexicalContext(
        name = Tiny,
        sections = [Section(
            title = "Section One",
            topics = [Topic(
                title = "Topic One",
                items = [
                    Struct(
                        name = Foo,
                        fields = (
                            bar = Required(Bar),
                            baz = Required(Baz),
                            baz_again = Required(Baz)
                        )
                    ),
                    Token(
                        name = Bar,
                        definitions = [TokenDefinition(scanner = Atom("bar"))]
                    ),
                    Token(
                        name = Baz,
                        definitions = [
                            TokenDefinition(scanner = Atom("baz1")),
                            TokenDefinition(scanner = Atom("baz2"))
                        ]
                    )
                ]
            )]
        )]
    )],
    built_ins = [BuiltInContext(
        name = Globals,
        scopes = [BuiltInScope(
            name = Global,
            definitions = [
                BuiltInSymbol(name = MySymbol, symbol = "mySymbol"),
                BuiltInFunction(
                    name = MyFixedFunction,
                    symbol = "myFixedFunction",
                    arity = Fixed(parameters = 2, returns = 1)
                ),
                BuiltInFunction(
                    name = MyVariadicFunction,
                    symbol = "myVariadicFunction",
                    arity = Variadic
                ),
                BuiltInFunction(
                    name = MyOverloadedFunction,
                    symbol = "myOverloadedFunction",
                    arity = Overloaded
                )
            ]
        )]
    )]
));

#[test]
#[allow(clippy::too_many_lines)] // asserts the full expected definition
fn definition() {
    assert_eq!(
        tiny::TinyDefinition::create(),
        Language {
            name: "Tiny".into(),
            root_item: "Foo".into(),
            versions: [
                Version::parse("1.0.0").unwrap(),
                Version::parse("2.0.0").unwrap(),
                Version::parse("3.0.0").unwrap(),
            ]
            .into(),
            evm_targets: IndexSet::from(["Cancun".into()]),
            contexts: vec![LexicalContext {
                name: "Tiny".into(),
                identifier_token: None,
                sections: vec![Section {
                    title: "Section One".into(),
                    topics: vec![Topic {
                        title: "Topic One".into(),
                        items: [
                            Item::Struct {
                                item: StructItem {
                                    name: "Foo".into(),
                                    documentable: None,
                                    enabled: None,
                                    switch_lexical_context: None,
                                    fields: [
                                        (
                                            "bar".into(),
                                            Field::Required {
                                                reference: "Bar".into()
                                            }
                                        ),
                                        (
                                            "baz".into(),
                                            Field::Required {
                                                reference: "Baz".into()
                                            }
                                        ),
                                        (
                                            "baz_again".into(),
                                            Field::Required {
                                                reference: "Baz".into()
                                            }
                                        )
                                    ]
                                    .into(),
                                    parser_options: None
                                }
                                .into()
                            },
                            Item::Token {
                                item: TokenItem {
                                    name: "Bar".into(),
                                    enabled: None,
                                    definitions: vec![TokenDefinition {
                                        scanner: TokenScanner::Atom { atom: "bar".into() },
                                        reject_suffix: None,
                                    }],
                                }
                                .into()
                            },
                            Item::Token {
                                item: TokenItem {
                                    name: "Baz".into(),
                                    enabled: None,
                                    definitions: vec![
                                        TokenDefinition {
                                            scanner: TokenScanner::Atom {
                                                atom: "baz1".into()
                                            },
                                            reject_suffix: None,
                                        },
                                        TokenDefinition {
                                            scanner: TokenScanner::Atom {
                                                atom: "baz2".into()
                                            },
                                            reject_suffix: None,
                                        }
                                    ],
                                }
                                .into()
                            }
                        ]
                        .into()
                    }],
                }],
            }],
            built_ins: vec![BuiltInContext {
                name: "Globals".into(),
                scopes: vec![BuiltInScope {
                    name: "Global".into(),
                    definitions: vec![
                        BuiltInDefinition::BuiltInSymbol {
                            item: BuiltInSymbol {
                                name: "MySymbol".into(),
                                symbol: "mySymbol".into(),
                                enabled: None,
                                evm_enabled: None,
                                internal_parameter: None,
                            }
                            .into()
                        },
                        BuiltInDefinition::BuiltInFunction {
                            item: BuiltInFunction {
                                name: "MyFixedFunction".into(),
                                symbol: "myFixedFunction".into(),
                                enabled: None,
                                evm_enabled: None,
                                internal_parameter: None,
                                arity: BuiltInArity::Fixed {
                                    parameters: 2,
                                    returns: 1,
                                },
                            }
                            .into()
                        },
                        BuiltInDefinition::BuiltInFunction {
                            item: BuiltInFunction {
                                name: "MyVariadicFunction".into(),
                                symbol: "myVariadicFunction".into(),
                                enabled: None,
                                evm_enabled: None,
                                internal_parameter: None,
                                arity: BuiltInArity::Variadic,
                            }
                            .into()
                        },
                        BuiltInDefinition::BuiltInFunction {
                            item: BuiltInFunction {
                                name: "MyOverloadedFunction".into(),
                                symbol: "myOverloadedFunction".into(),
                                enabled: None,
                                evm_enabled: None,
                                internal_parameter: None,
                                arity: BuiltInArity::Overloaded,
                            }
                            .into()
                        },
                    ],
                }],
                reserved_names: None,
            }],
        }
        .into(),
    );
}
