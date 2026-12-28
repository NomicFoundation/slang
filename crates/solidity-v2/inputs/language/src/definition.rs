pub use solidity::SolidityDefinition;

language_v2_macros::compile!(Language(
    name = Solidity,
    root_item = SourceUnit,
    versions = [
        "0.8.0",  "0.8.1",  "0.8.2",  "0.8.3",  "0.8.4",  "0.8.5",  "0.8.6",  "0.8.7",  "0.8.8",  "0.8.9",
        "0.8.10", "0.8.11", "0.8.12", "0.8.13", "0.8.14", "0.8.15", "0.8.16", "0.8.17", "0.8.18", "0.8.19",
        "0.8.20", "0.8.21", "0.8.22", "0.8.23", "0.8.24", "0.8.25", "0.8.26", "0.8.27", "0.8.28", "0.8.29",
        "0.8.30", "0.8.31", "0.8.32", "0.8.33", "0.8.34", "0.8.35", "0.8.36", "0.8.37", "0.8.38", "0.8.39",
        "0.9.0"
    ],
    evm_targets = [
        Frontier, Homestead, TangerineWhistle, SpuriousDragon, Byzantium, Constantinople, Petersburg,
        Istanbul, Berlin, London, Paris, Shanghai, Cancun, Prague, Osaka, Amsterdam
    ],
    contexts = [
        LexicalContext(
            name = Pragma,
            identifier_token = PragmaIdentifier,
            sections = [Section(
                title = "Pragma",
                topics = [
                    Topic(
                        title = "Pragma Directives",
                        items = [
                            Enum(
                                name = Pragma,
                                variants = [
                                    EnumVariant(reference = VersionPragma),
                                    EnumVariant(reference = AbicoderPragma),
                                    EnumVariant(reference = ExperimentalPragma)
                                ]
                            ),
                            Struct(
                                name = AbicoderPragma,
                                fields = (
                                    abicoder_keyword = Required(AbicoderKeyword),
                                    version = Required(AbicoderVersion)
                                )
                            ),
                            Struct(
                                name = ExperimentalPragma,
                                fields = (
                                    experimental_keyword = Required(ExperimentalKeyword),
                                    feature = Required(ExperimentalFeature)
                                )
                            ),
                            Enum(
                                name = AbicoderVersion,
                                variants = [
                                    EnumVariant(reference = AbicoderV1Keyword, enabled = Till("0.9.0")),
                                    EnumVariant(reference = AbicoderV2Keyword)
                                ]
                            ),
                            Enum(
                                name = ExperimentalFeature,
                                variants = [
                                    EnumVariant(reference = ABIEncoderV2Keyword, enabled = Till("0.9.0")),
                                    EnumVariant(reference = SMTCheckerKeyword, enabled = Till("0.9.0")),
                                    EnumVariant(
                                        reference = SolidityKeyword,
                                        enabled = Range(from = "0.8.21", till = "0.8.37")
                                    ),
                                    EnumVariant(reference = PragmaStringLiteral)
                                ]
                            ),
                            Struct(
                                name = VersionPragma,
                                fields = (
                                    solidity_keyword = Required(SolidityKeyword),
                                    sets = Required(VersionPragmaExpressionSets)
                                )
                            ),
                            Separated(
                                name = VersionPragmaExpressionSets,
                                reference = VersionPragmaExpressionSet,
                                separator = PragmaBarBar
                            ),
                            Repeated(name = VersionPragmaExpressionSet, reference = VersionPragmaExpression),
                            Enum(
                                name = VersionPragmaExpression,
                                variants = [
                                    EnumVariant(reference = VersionPragmaRange),
                                    EnumVariant(reference = VersionPragmaTerm)
                                ]
                            ),
                            Struct(
                                name = VersionPragmaRange,
                                fields = (
                                    start = Required(VersionPragmaSpecifier),
                                    minus = Required(PragmaMinus),
                                    end = Required(VersionPragmaSpecifier)
                                )
                            ),
                            Struct(
                                name = VersionPragmaTerm,
                                fields = (
                                    operator = Optional(reference = VersionPragmaOperator),
                                    specifier = Required(VersionPragmaSpecifier)
                                )
                            ),
                            Enum(
                                name = VersionPragmaOperator,
                                variants = [
                                    EnumVariant(reference = PragmaCaret),
                                    EnumVariant(reference = PragmaTilde),
                                    EnumVariant(reference = PragmaEqual),
                                    EnumVariant(reference = PragmaLessThan),
                                    EnumVariant(reference = PragmaGreaterThan),
                                    EnumVariant(reference = PragmaLessThanEqual),
                                    EnumVariant(reference = PragmaGreaterThanEqual)
                                ]
                            ),
                            Enum(
                                name = VersionPragmaSpecifier,
                                variants = [
                                    EnumVariant(reference = VersionPragmaComponents),
                                    EnumVariant(reference = PragmaStringLiteral)
                                ]
                            ),
                            Separated(
                                name = VersionPragmaComponents,
                                reference = VersionPragmaComponent,
                                separator = PragmaPeriod
                            ),
                            // Matches a whole word, so that a keyword can't match the start of a longer word, like
                            // `solidity0` in `pragma solidity0.8.0;`.
                            // It is never enabled: the lexer matches it, but no rule accepts it.
                            Token(
                                name = PragmaIdentifier,
                                enabled = Never,
                                definitions = [TokenDefinition(
                                        scanner = Sequence([
                                        Fragment(PragmaIdentifierStart),
                                        ZeroOrMore(Choice([
                                            Fragment(PragmaIdentifierStart),
                                            Range(inclusive_start = '0', inclusive_end = '9')
                                        ]))
                                    ])
                                )]
                            ),
                            Fragment(
                                name = PragmaIdentifierStart,
                                enabled = Never,
                                scanner = Choice([
                                    Atom("_"),
                                    Atom("$"),
                                    Range(inclusive_start = 'a', inclusive_end = 'z'),
                                    Range(inclusive_start = 'A', inclusive_end = 'Z')
                                ])
                            ),
                            Token(
                                name = VersionPragmaComponent,
                                definitions = [TokenDefinition(
                                    scanner = OneOrMore(Choice([
                                        Range(inclusive_start = '0', inclusive_end = '9'),
                                        Atom("x"),
                                        Atom("X"),
                                        Atom("*")
                                    ]))
                                )]
                            )
                        ]
                    ),
                    Topic(
                        title = "Pragma Keywords",
                        items = [
                            Keyword(name = AbicoderKeyword, scanner = Atom("abicoder")),
                            Keyword(name = ExperimentalKeyword, scanner = Atom("experimental")),
                            Keyword(
                                name = AbicoderV1Keyword,
                                enabled = Till("0.9.0"),
                                scanner = Atom("v1")
                            ),
                            Keyword(name = AbicoderV2Keyword, scanner = Atom("v2")),
                            Keyword(
                                name = ABIEncoderV2Keyword,
                                enabled = Till("0.9.0"),
                                scanner = Atom("ABIEncoderV2")
                            ),
                            Keyword(
                                name = SMTCheckerKeyword,
                                enabled = Till("0.9.0"),
                                scanner = Atom("SMTChecker")
                            ),
                            Keyword(name = SolidityKeyword, scanner = Atom("solidity"))
                        ]
                    ),
                    Topic(
                        title = "Pragma Punctuation",
                        items = [
                            Token(
                                name = PragmaBarBar,
                                definitions = [TokenDefinition(scanner = Atom("||"))]
                            ),
                            Token(
                                name = PragmaCaret,
                                definitions = [TokenDefinition(scanner = Atom("^"))]
                            ),
                            Token(
                                name = PragmaEqual,
                                definitions = [TokenDefinition(scanner = Atom("="))]
                            ),
                            Token(
                                name = PragmaGreaterThan,
                                definitions = [TokenDefinition(scanner = Atom(">"))]
                            ),
                            Token(
                                name = PragmaGreaterThanEqual,
                                definitions = [TokenDefinition(scanner = Atom(">="))]
                            ),
                            Token(
                                name = PragmaLessThan,
                                definitions = [TokenDefinition(scanner = Atom("<"))]
                            ),
                            Token(
                                name = PragmaLessThanEqual,
                                definitions = [TokenDefinition(scanner = Atom("<="))]
                            ),
                            Token(
                                name = PragmaMinus,
                                definitions = [TokenDefinition(scanner = Atom("-"))]
                            ),
                            Token(
                                name = PragmaPeriod,
                                definitions = [TokenDefinition(scanner = Atom("."))]
                            ),
                            Token(
                                name = PragmaSemicolon,
                                definitions = [TokenDefinition(scanner = Atom(";"))]
                            ),
                            Token(
                                name = PragmaTilde,
                                definitions = [TokenDefinition(scanner = Atom("~"))]
                            )
                        ]
                    ),
                    Topic(
                        title = "Pragma String Literals",
                        items = [
                            Token(
                                name = PragmaStringLiteral,
                                definitions = [TokenDefinition(
                                    scanner = Choice([
                                        Sequence([
                                            Atom("'"),
                                            ZeroOrMore(Choice([
                                                Fragment(PragmaEscapeSequence),
                                                Range(inclusive_start = ' ', inclusive_end = '&'),
                                                Range(inclusive_start = '(', inclusive_end = '['),
                                                Range(inclusive_start = ']', inclusive_end = '~')
                                            ])),
                                            Atom("'")
                                        ]),
                                        Sequence([
                                            Atom("\""),
                                            ZeroOrMore(Choice([
                                                Fragment(PragmaEscapeSequence),
                                                Range(inclusive_start = ' ', inclusive_end = '!'),
                                                Range(inclusive_start = '#', inclusive_end = '['),
                                                Range(inclusive_start = ']', inclusive_end = '~')
                                            ])),
                                            Atom("\"")
                                        ])
                                    ])
                                )]
                            ),
                            Fragment(
                                name = PragmaEscapeSequence,
                                scanner = Sequence([
                                    Atom("\\"),
                                    Choice([
                                        Fragment(PragmaAsciiEscape),
                                        Fragment(PragmaHexByteEscape),
                                        Fragment(PragmaUnicodeEscape)
                                    ])
                                ])
                            ),
                            Fragment(
                                name = PragmaAsciiEscape,
                                scanner = Choice([
                                    Atom("n"),
                                    Atom("r"),
                                    Atom("t"),
                                    Atom("'"),
                                    Atom("\""),
                                    Atom("\\"),
                                    Atom("\r\n"),
                                    Atom("\r"),
                                    Atom("\n")
                                ])
                            ),
                            Fragment(
                                name = PragmaHexByteEscape,
                                scanner = Sequence([
                                    Atom("x"),
                                    Fragment(PragmaHexCharacter),
                                    Fragment(PragmaHexCharacter)
                                ])
                            ),
                            Fragment(
                                name = PragmaUnicodeEscape,
                                scanner = Sequence([
                                    Atom("u"),
                                    Fragment(PragmaHexCharacter),
                                    Fragment(PragmaHexCharacter),
                                    Fragment(PragmaHexCharacter),
                                    Fragment(PragmaHexCharacter)
                                ])
                            ),
                            Fragment(
                                name = PragmaHexCharacter,
                                scanner = Choice([
                                    Range(inclusive_start = '0', inclusive_end = '9'),
                                    Range(inclusive_start = 'a', inclusive_end = 'f'),
                                    Range(inclusive_start = 'A', inclusive_end = 'F')
                                ])
                            )
                        ]
                    ),
                    Topic(
                        title = "Pragma Trivia",
                        items = [
                            Trivia(
                                name = PragmaWhitespace,
                                scanner = OneOrMore(Choice([Atom(" "), Atom("\t")]))
                            ),
                            Trivia(
                                name = PragmaEndOfLine,
                                scanner = Choice([
                                    Atom("\n"),
                                    Sequence([Atom("\r"), Optional(Atom("\n"))])
                                ])
                            ),
                            Trivia(
                                name = PragmaSingleLineComment,
                                category = RegularComment,
                                scanner = Sequence([Atom("//"), ZeroOrMore(Not(['\r', '\n']))])
                            ),
                            Trivia(
                                name = PragmaMultiLineComment,
                                category = RegularComment,
                                // https://stackoverflow.com/a/36328890
                                scanner = Sequence([
                                    Atom("/*"),
                                    ZeroOrMore(Not(['*'])),
                                    OneOrMore(Atom("*")),
                                    ZeroOrMore(Sequence([
                                        Not(['/', '*']),
                                        ZeroOrMore(Not(['*'])),
                                        OneOrMore(Atom("*"))
                                    ])),
                                    Atom("/")
                                ])
                            ),
                            Trivia(
                                name = PragmaSingleLineNatSpecComment,
                                category = NatSpecComment,
                                // `////` is a regular comment
                                scanner = Sequence([
                                    Atom("///"),
                                    Optional(Sequence([Not(['/', '\r', '\n']), ZeroOrMore(Not(['\r', '\n']))]))
                                ])
                            ),
                            Trivia(
                                name = PragmaMultiLineNatSpecComment,
                                category = NatSpecComment,
                                // https://stackoverflow.com/a/36328890
                                scanner = Sequence([
                                    Atom("/**"),
                                    // `/**/` and `/***` are regular comments
                                    Not(['/', '*']),
                                    ZeroOrMore(Not(['*'])),
                                    OneOrMore(Atom("*")),
                                    ZeroOrMore(Sequence([
                                        Not(['/', '*']),
                                        ZeroOrMore(Not(['*'])),
                                        OneOrMore(Atom("*"))
                                    ])),
                                    Atom("/")
                                ])
                            )
                        ]
                    )
                ]
            )]
        ),
        LexicalContext(
            name = Solidity,
            identifier_token = Identifier,
            sections = [
                Section(
                    title = "File Structure",
                    topics = [
                        Topic(
                            title = "Source Unit",
                            items = [
                                Struct(
                                    name = SourceUnit,
                                    fields = (members = Required(SourceUnitMembers)),
                                    parser_options = ParserOptions(inline = false)
                                ),
                                Repeated(
                                    name = SourceUnitMembers,
                                    reference = SourceUnitMember,
                                    allow_empty = true
                                ),
                                Enum(
                                    name = SourceUnitMember,
                                    variants = [
                                        EnumVariant(reference = PragmaDirective),
                                        EnumVariant(reference = ImportDirective),
                                        EnumVariant(reference = ContractDefinition),
                                        EnumVariant(reference = InterfaceDefinition),
                                        EnumVariant(reference = LibraryDefinition),
                                        EnumVariant(reference = StructDefinition),
                                        EnumVariant(reference = EnumDefinition),
                                        EnumVariant(reference = FunctionDefinition),
                                        EnumVariant(
                                            reference = ErrorDefinition,
                                            enabled = From("0.8.4")
                                        ),
                                        EnumVariant(
                                            reference = UserDefinedValueTypeDefinition,
                                            enabled = From("0.8.8")
                                        ),
                                        EnumVariant(
                                            reference = UsingDirective,
                                            enabled = From("0.8.13")
                                        ),
                                        EnumVariant(
                                            reference = EventDefinition,
                                            enabled = From("0.8.22")
                                        ),
                                        EnumVariant(reference = ConstantDefinition)
                                    ]
                                ),
                                Struct(
                                    name = PragmaDirective,
                                    switch_lexical_context = Pragma,
                                    fields = (
                                        pragma_keyword = Required(PragmaKeyword),
                                        pragma = Required(Pragma),
                                        semicolon = Required(PragmaSemicolon)
                                    )
                                ),
                                Struct(
                                    name = ImportDirective,
                                    fields = (
                                        import_keyword = Required(ImportKeyword),
                                        clause = Required(ImportClause),
                                        semicolon = Required(Semicolon)
                                    )
                                ),
                                Struct(
                                    name = UsingDirective,
                                    fields = (
                                        using_keyword = Required(UsingKeyword),
                                        clause = Required(UsingClause),
                                        for_keyword = Required(ForKeyword),
                                        target = Required(UsingTarget),
                                        global_keyword = Optional(
                                            reference = GlobalKeyword,
                                            enabled = From("0.8.13")
                                        ),
                                        semicolon = Required(Semicolon)
                                    )
                                )
                            ]
                        ),
                        Topic(
                            title = "Import Directives",
                            items = [
                                Enum(
                                    name = ImportClause,
                                    variants = [
                                        EnumVariant(reference = PathImport),
                                        EnumVariant(reference = NamedImport),
                                        EnumVariant(reference = ImportDeconstruction)
                                    ]
                                ),
                                Struct(
                                    name = PathImport,
                                    fields = (
                                        path = Required(StringLiteral),
                                        alias = Optional(reference = ImportAlias)
                                    )
                                ),
                                Struct(
                                    name = NamedImport,
                                    fields = (
                                        asterisk = Required(Asterisk),
                                        alias = Required(ImportAlias),
                                        from_keyword = Required(FromKeyword),
                                        path = Required(StringLiteral)
                                    )
                                ),
                                Struct(
                                    name = ImportDeconstruction,
                                    fields = (
                                        open_brace = Required(OpenBrace),
                                        symbols = Required(ImportDeconstructionSymbols),
                                        close_brace = Required(CloseBrace),
                                        from_keyword = Required(FromKeyword),
                                        path = Required(StringLiteral)
                                    )
                                ),
                                Separated(
                                    name = ImportDeconstructionSymbols,
                                    reference = ImportDeconstructionSymbol,
                                    separator = Comma
                                ),
                                Struct(
                                    name = ImportDeconstructionSymbol,
                                    fields = (
                                        name = Required(Identifier),
                                        alias = Optional(reference = ImportAlias)
                                    )
                                ),
                                Struct(
                                    name = ImportAlias,
                                    fields = (
                                        as_keyword = Required(AsKeyword),
                                        identifier = Required(Identifier)
                                    )
                                )
                            ]
                        ),
                        Topic(
                            title = "Using Directives",
                            items = [
                                Enum(
                                    name = UsingClause,
                                    variants = [
                                        EnumVariant(reference = IdentifierPath),
                                        EnumVariant(
                                            reference = UsingDeconstruction,
                                            enabled = From("0.8.13")
                                        )
                                    ]
                                ),
                                Struct(
                                    name = UsingDeconstruction,
                                    enabled = From("0.8.13"),
                                    fields = (
                                        open_brace = Required(OpenBrace),
                                        symbols = Required(UsingDeconstructionSymbols),
                                        close_brace = Required(CloseBrace)
                                    )
                                ),
                                Separated(
                                    name = UsingDeconstructionSymbols,
                                    reference = UsingDeconstructionSymbol,
                                    separator = Comma,
                                    enabled = From("0.8.13")
                                ),
                                Struct(
                                    name = UsingDeconstructionSymbol,
                                    enabled = From("0.8.13"),
                                    fields = (
                                        name = Required(IdentifierPath),
                                        alias = Optional(
                                            reference = UsingAlias,
                                            enabled = From("0.8.19")
                                        )
                                    )
                                ),
                                Struct(
                                    name = UsingAlias,
                                    enabled = From("0.8.19"),
                                    fields = (
                                        as_keyword = Required(AsKeyword),
                                        operator = Required(UsingOperator)
                                    )
                                ),
                                Enum(
                                    name = UsingOperator,
                                    enabled = From("0.8.19"),
                                    variants = [
                                        EnumVariant(reference = Ampersand),
                                        EnumVariant(reference = Asterisk),
                                        EnumVariant(reference = BangEqual),
                                        EnumVariant(reference = Bar),
                                        EnumVariant(reference = Caret),
                                        EnumVariant(reference = EqualEqual),
                                        EnumVariant(reference = GreaterThan),
                                        EnumVariant(reference = GreaterThanEqual),
                                        EnumVariant(reference = LessThan),
                                        EnumVariant(reference = LessThanEqual),
                                        EnumVariant(reference = Minus),
                                        EnumVariant(reference = Percent),
                                        EnumVariant(reference = Plus),
                                        EnumVariant(reference = Slash),
                                        EnumVariant(reference = Tilde)
                                    ]
                                ),
                                Enum(
                                    name = UsingTarget,
                                    variants = [
                                        EnumVariant(reference = TypeName),
                                        EnumVariant(reference = Asterisk)
                                    ]
                                )
                            ]
                        ),
                        Topic(
                            title = "Keywords",
                            items = [
                                Keyword(name = AbstractKeyword, scanner = Atom("abstract")),
                                Keyword(
                                    // `address` is a reserved keyword, but it can still be used as an identifier in some contexts,
                                    // in particular as a member access (e.g., `myPayload.address`) or as an identifier
                                    // path
                                    // See `IdentifierPathElement` for details
                                    name = AddressKeyword,
                                    scanner = Atom("address")
                                ),
                                Keyword(
                                    name = AfterKeyword,
                                    enabled = Never,
                                    scanner = Atom("after")
                                ),
                                Keyword(
                                    name = AliasKeyword,
                                    enabled = Never,
                                    scanner = Atom("alias")
                                ),
                                Keyword(name = AnonymousKeyword, scanner = Atom("anonymous")),
                                Keyword(
                                    name = ApplyKeyword,
                                    enabled = Never,
                                    scanner = Atom("apply")
                                ),
                                Keyword(name = AsKeyword, scanner = Atom("as")),
                                Keyword(name = AssemblyKeyword, scanner = Atom("assembly")),
                                Keyword(
                                    name = AtKeyword,
                                    enabled = From("0.8.29"),
                                    reserved = Never,
                                    scanner = Atom("at")
                                ),
                                Keyword(
                                    name = AutoKeyword,
                                    enabled = Never,
                                    scanner = Atom("auto")
                                ),
                                Keyword(name = BoolKeyword, scanner = Atom("bool")),
                                Keyword(name = BreakKeyword, scanner = Atom("break")),
                                Keyword(
                                    name = ByteKeyword,
                                    enabled = Never,
                                    scanner = Atom("byte")
                                ),
                                Keyword(
                                    name = BytesKeyword,
                                    scanner = Sequence([
                                        Atom("bytes"),
                                        Optional(Choice([
                                            Atom("1"),
                                            Atom("2"),
                                            Atom("3"),
                                            Atom("4"),
                                            Atom("5"),
                                            Atom("6"),
                                            Atom("7"),
                                            Atom("8"),
                                            Atom("9"),
                                            Atom("10"),
                                            Atom("11"),
                                            Atom("12"),
                                            Atom("13"),
                                            Atom("14"),
                                            Atom("15"),
                                            Atom("16"),
                                            Atom("17"),
                                            Atom("18"),
                                            Atom("19"),
                                            Atom("20"),
                                            Atom("21"),
                                            Atom("22"),
                                            Atom("23"),
                                            Atom("24"),
                                            Atom("25"),
                                            Atom("26"),
                                            Atom("27"),
                                            Atom("28"),
                                            Atom("29"),
                                            Atom("30"),
                                            Atom("31"),
                                            Atom("32")
                                        ]))
                                    ])
                                ),
                                Keyword(name = CallDataKeyword, scanner = Atom("calldata")),
                                Keyword(
                                    name = CaseKeyword,
                                    enabled = Never,
                                    scanner = Atom("case")
                                ),
                                Keyword(name = CatchKeyword, scanner = Atom("catch")),
                                Keyword(name = ConstantKeyword, scanner = Atom("constant")),
                                Keyword(name = ConstructorKeyword, scanner = Atom("constructor")),
                                Keyword(name = ContinueKeyword, scanner = Atom("continue")),
                                Keyword(name = ContractKeyword, scanner = Atom("contract")),
                                Keyword(
                                    name = CopyOfKeyword,
                                    enabled = Never,
                                    scanner = Atom("copyof")
                                ),
                                Keyword(name = DaysKeyword, scanner = Atom("days")),
                                Keyword(
                                    name = DefaultKeyword,
                                    enabled = Never,
                                    scanner = Atom("default")
                                ),
                                Keyword(
                                    name = DefineKeyword,
                                    enabled = Never,
                                    scanner = Atom("define")
                                ),
                                Keyword(name = DeleteKeyword, scanner = Atom("delete")),
                                Keyword(name = DoKeyword, scanner = Atom("do")),
                                Keyword(name = ElseKeyword, scanner = Atom("else")),
                                Keyword(name = EmitKeyword, scanner = Atom("emit")),
                                Keyword(name = EnumKeyword, scanner = Atom("enum")),
                                Keyword(
                                    name = ErrorKeyword,
                                    enabled = From("0.8.4"),
                                    reserved = Never,
                                    scanner = Atom("error")
                                ),
                                Keyword(name = EtherKeyword, scanner = Atom("ether")),
                                Keyword(name = EventKeyword, scanner = Atom("event")),
                                Keyword(name = ExternalKeyword, scanner = Atom("external")),
                                Keyword(name = FallbackKeyword, scanner = Atom("fallback")),
                                Keyword(name = FalseKeyword, scanner = Atom("false")),
                                Keyword(
                                    name = FinalKeyword,
                                    enabled = Never,
                                    scanner = Atom("final")
                                ),
                                Keyword(
                                    name = FixedKeyword,
                                    scanner = Sequence([
                                        Atom("fixed"),
                                        Optional(Choice([
                                            Sequence([
                                                Choice([
                                                    Atom("8"),
                                                    Atom("16"),
                                                    Atom("24"),
                                                    Atom("32"),
                                                    Atom("40"),
                                                    Atom("48"),
                                                    Atom("56"),
                                                    Atom("64"),
                                                    Atom("72"),
                                                    Atom("80"),
                                                    Atom("88"),
                                                    Atom("96"),
                                                    Atom("104"),
                                                    Atom("112"),
                                                    Atom("120"),
                                                    Atom("128"),
                                                    Atom("136"),
                                                    Atom("144"),
                                                    Atom("152"),
                                                    Atom("160"),
                                                    Atom("168"),
                                                    Atom("176")
                                                ]),
                                                Atom("x"),
                                                Choice([
                                                    Atom("8"),
                                                    Atom("16"),
                                                    Atom("24"),
                                                    Atom("32"),
                                                    Atom("40"),
                                                    Atom("48"),
                                                    Atom("56"),
                                                    Atom("64"),
                                                    Atom("72"),
                                                    Atom("80")
                                                ])
                                            ]),
                                            Choice([
                                                Atom("184x8"),
                                                Atom("184x16"),
                                                Atom("184x24"),
                                                Atom("184x32"),
                                                Atom("184x40"),
                                                Atom("184x48"),
                                                Atom("184x56"),
                                                Atom("184x64"),
                                                Atom("184x72"),
                                                Atom("192x8"),
                                                Atom("192x16"),
                                                Atom("192x24"),
                                                Atom("192x32"),
                                                Atom("192x40"),
                                                Atom("192x48"),
                                                Atom("192x56"),
                                                Atom("192x64"),
                                                Atom("200x8"),
                                                Atom("200x16"),
                                                Atom("200x24"),
                                                Atom("200x32"),
                                                Atom("200x40"),
                                                Atom("200x48"),
                                                Atom("200x56"),
                                                Atom("208x8"),
                                                Atom("208x16"),
                                                Atom("208x24"),
                                                Atom("208x32"),
                                                Atom("208x40"),
                                                Atom("208x48"),
                                                Atom("216x8"),
                                                Atom("216x16"),
                                                Atom("216x24"),
                                                Atom("216x32"),
                                                Atom("216x40"),
                                                Atom("224x8"),
                                                Atom("224x16"),
                                                Atom("224x24"),
                                                Atom("224x32"),
                                                Atom("232x8"),
                                                Atom("232x16"),
                                                Atom("232x24"),
                                                Atom("240x8"),
                                                Atom("240x16"),
                                                Atom("248x8")
                                            ]),
                                            Choice([
                                                Atom("184x80"),
                                                Atom("192x72"),
                                                Atom("192x80"),
                                                Atom("200x64"),
                                                Atom("200x72"),
                                                Atom("200x80"),
                                                Atom("208x56"),
                                                Atom("208x64"),
                                                Atom("208x72"),
                                                Atom("208x80"),
                                                Atom("216x48"),
                                                Atom("216x56"),
                                                Atom("216x64"),
                                                Atom("216x72"),
                                                Atom("216x80"),
                                                Atom("224x40"),
                                                Atom("224x48"),
                                                Atom("224x56"),
                                                Atom("224x64"),
                                                Atom("224x72"),
                                                Atom("224x80"),
                                                Atom("232x32"),
                                                Atom("232x40"),
                                                Atom("232x48"),
                                                Atom("232x56"),
                                                Atom("232x64"),
                                                Atom("232x72"),
                                                Atom("232x80"),
                                                Atom("240x24"),
                                                Atom("240x32"),
                                                Atom("240x40"),
                                                Atom("240x48"),
                                                Atom("240x56"),
                                                Atom("240x64"),
                                                Atom("240x72"),
                                                Atom("240x80"),
                                                Atom("248x16"),
                                                Atom("248x24"),
                                                Atom("248x32"),
                                                Atom("248x40"),
                                                Atom("248x48"),
                                                Atom("248x56"),
                                                Atom("248x64"),
                                                Atom("248x72"),
                                                Atom("248x80"),
                                                Atom("256x8"),
                                                Atom("256x16"),
                                                Atom("256x24"),
                                                Atom("256x32"),
                                                Atom("256x40"),
                                                Atom("256x48"),
                                                Atom("256x56"),
                                                Atom("256x64"),
                                                Atom("256x72"),
                                                Atom("256x80")
                                            ]),
                                            Sequence([
                                                Choice([
                                                    Atom("8"),
                                                    Atom("16"),
                                                    Atom("24"),
                                                    Atom("32"),
                                                    Atom("40"),
                                                    Atom("48"),
                                                    Atom("56"),
                                                    Atom("64"),
                                                    Atom("72"),
                                                    Atom("80"),
                                                    Atom("88"),
                                                    Atom("96"),
                                                    Atom("104"),
                                                    Atom("112"),
                                                    Atom("120"),
                                                    Atom("128"),
                                                    Atom("136"),
                                                    Atom("144"),
                                                    Atom("152"),
                                                    Atom("160"),
                                                    Atom("168"),
                                                    Atom("176"),
                                                    Atom("184"),
                                                    Atom("192"),
                                                    Atom("200"),
                                                    Atom("208"),
                                                    Atom("216"),
                                                    Atom("224"),
                                                    Atom("232"),
                                                    Atom("240"),
                                                    Atom("248"),
                                                    Atom("256")
                                                ]),
                                                Atom("x"),
                                                Choice([
                                                    Atom("0"),
                                                    Atom("1"),
                                                    Atom("2"),
                                                    Atom("3"),
                                                    Atom("4"),
                                                    Atom("5"),
                                                    Atom("6"),
                                                    Atom("7"),
                                                    Atom("9"),
                                                    Atom("10"),
                                                    Atom("11"),
                                                    Atom("12"),
                                                    Atom("13"),
                                                    Atom("14"),
                                                    Atom("15"),
                                                    Atom("17"),
                                                    Atom("18"),
                                                    Atom("19"),
                                                    Atom("20"),
                                                    Atom("21"),
                                                    Atom("22"),
                                                    Atom("23"),
                                                    Atom("25"),
                                                    Atom("26"),
                                                    Atom("27"),
                                                    Atom("28"),
                                                    Atom("29"),
                                                    Atom("30"),
                                                    Atom("31"),
                                                    Atom("33"),
                                                    Atom("34"),
                                                    Atom("35"),
                                                    Atom("36"),
                                                    Atom("37"),
                                                    Atom("38"),
                                                    Atom("39"),
                                                    Atom("41"),
                                                    Atom("42"),
                                                    Atom("43"),
                                                    Atom("44"),
                                                    Atom("45"),
                                                    Atom("46"),
                                                    Atom("47"),
                                                    Atom("49"),
                                                    Atom("50"),
                                                    Atom("51"),
                                                    Atom("52"),
                                                    Atom("53"),
                                                    Atom("54"),
                                                    Atom("55"),
                                                    Atom("57"),
                                                    Atom("58"),
                                                    Atom("59"),
                                                    Atom("60"),
                                                    Atom("61"),
                                                    Atom("62"),
                                                    Atom("63"),
                                                    Atom("65"),
                                                    Atom("66"),
                                                    Atom("67"),
                                                    Atom("68"),
                                                    Atom("69"),
                                                    Atom("70"),
                                                    Atom("71"),
                                                    Atom("73"),
                                                    Atom("74"),
                                                    Atom("75"),
                                                    Atom("76"),
                                                    Atom("77"),
                                                    Atom("78"),
                                                    Atom("79")
                                                ])
                                            ])
                                        ]))
                                    ])
                                ),
                                Keyword(name = ForKeyword, scanner = Atom("for")),
                                Keyword(
                                    name = FromKeyword,
                                    reserved = Never,
                                    scanner = Atom("from")
                                ),
                                Keyword(name = FunctionKeyword, scanner = Atom("function")),
                                Keyword(
                                    name = GlobalKeyword,
                                    enabled = From("0.8.13"),
                                    reserved = Never,
                                    scanner = Atom("global")
                                ),
                                Keyword(name = GweiKeyword, scanner = Atom("gwei")),
                                Keyword(
                                    name = HexKeyword,
                                    enabled = Never,
                                    scanner = Atom("hex")
                                ),
                                Keyword(name = HoursKeyword, scanner = Atom("hours")),
                                Keyword(name = IfKeyword, scanner = Atom("if")),
                                Keyword(name = ImmutableKeyword, scanner = Atom("immutable")),
                                Keyword(
                                    name = ImplementsKeyword,
                                    enabled = Never,
                                    scanner = Atom("implements")
                                ),
                                Keyword(name = ImportKeyword, scanner = Atom("import")),
                                Keyword(name = IndexedKeyword, scanner = Atom("indexed")),
                                Keyword(
                                    name = InKeyword,
                                    enabled = Never,
                                    scanner = Atom("in")
                                ),
                                Keyword(
                                    name = InlineKeyword,
                                    enabled = Never,
                                    scanner = Atom("inline")
                                ),
                                Keyword(name = InterfaceKeyword, scanner = Atom("interface")),
                                Keyword(name = InternalKeyword, scanner = Atom("internal")),
                                Keyword(
                                    name = IntKeyword,
                                    scanner = Sequence([
                                        Atom("int"),
                                        Optional(Choice([
                                            Atom("8"),
                                            Atom("16"),
                                            Atom("24"),
                                            Atom("32"),
                                            Atom("40"),
                                            Atom("48"),
                                            Atom("56"),
                                            Atom("64"),
                                            Atom("72"),
                                            Atom("80"),
                                            Atom("88"),
                                            Atom("96"),
                                            Atom("104"),
                                            Atom("112"),
                                            Atom("120"),
                                            Atom("128"),
                                            Atom("136"),
                                            Atom("144"),
                                            Atom("152"),
                                            Atom("160"),
                                            Atom("168"),
                                            Atom("176"),
                                            Atom("184"),
                                            Atom("192"),
                                            Atom("200"),
                                            Atom("208"),
                                            Atom("216"),
                                            Atom("224"),
                                            Atom("232"),
                                            Atom("240"),
                                            Atom("248"),
                                            Atom("256")
                                        ]))
                                    ])
                                ),
                                Keyword(name = IsKeyword, scanner = Atom("is")),
                                Keyword(
                                    name = LayoutKeyword,
                                    enabled = From("0.8.29"),
                                    reserved = Never,
                                    scanner = Atom("layout")
                                ),
                                Keyword(
                                    name = LetKeyword,
                                    enabled = Never,
                                    scanner = Atom("let")
                                ),
                                Keyword(name = LibraryKeyword, scanner = Atom("library")),
                                Keyword(
                                    name = MacroKeyword,
                                    enabled = Never,
                                    scanner = Atom("macro")
                                ),
                                Keyword(name = MappingKeyword, scanner = Atom("mapping")),
                                Keyword(
                                    name = MatchKeyword,
                                    enabled = Never,
                                    scanner = Atom("match")
                                ),
                                Keyword(name = MemoryKeyword, scanner = Atom("memory")),
                                Keyword(name = MinutesKeyword, scanner = Atom("minutes")),
                                Keyword(name = ModifierKeyword, scanner = Atom("modifier")),
                                Keyword(
                                    name = MutableKeyword,
                                    enabled = Never,
                                    scanner = Atom("mutable")
                                ),
                                Keyword(name = NewKeyword, scanner = Atom("new")),
                                Keyword(
                                    name = NullKeyword,
                                    enabled = Never,
                                    scanner = Atom("null")
                                ),
                                Keyword(
                                    name = OfKeyword,
                                    enabled = Never,
                                    scanner = Atom("of")
                                ),
                                Keyword(name = OverrideKeyword, scanner = Atom("override")),
                                Keyword(
                                    name = PartialKeyword,
                                    enabled = Never,
                                    scanner = Atom("partial")
                                ),
                                Keyword(name = PayableKeyword, scanner = Atom("payable")),
                                Keyword(name = PragmaKeyword, scanner = Atom("pragma")),
                                Keyword(name = PrivateKeyword, scanner = Atom("private")),
                                Keyword(
                                    name = PromiseKeyword,
                                    enabled = Never,
                                    scanner = Atom("promise")
                                ),
                                Keyword(name = PublicKeyword, scanner = Atom("public")),
                                Keyword(name = PureKeyword, scanner = Atom("pure")),
                                Keyword(name = ReceiveKeyword, scanner = Atom("receive")),
                                Keyword(
                                    name = ReferenceKeyword,
                                    enabled = Never,
                                    scanner = Atom("reference")
                                ),
                                Keyword(
                                    name = RelocatableKeyword,
                                    enabled = Never,
                                    scanner = Atom("relocatable")
                                ),
                                Keyword(name = ReturnKeyword, scanner = Atom("return")),
                                Keyword(name = ReturnsKeyword, scanner = Atom("returns")),
                                Keyword(
                                    name = RevertKeyword,
                                    enabled = From("0.8.4"),
                                    reserved = Never,
                                    scanner = Atom("revert")
                                ),
                                Keyword(
                                    name = SealedKeyword,
                                    enabled = Never,
                                    scanner = Atom("sealed")
                                ),
                                Keyword(name = SecondsKeyword, scanner = Atom("seconds")),
                                Keyword(
                                    name = SizeOfKeyword,
                                    enabled = Never,
                                    scanner = Atom("sizeof")
                                ),
                                Keyword(
                                    name = StaticKeyword,
                                    enabled = Never,
                                    scanner = Atom("static")
                                ),
                                Keyword(name = StorageKeyword, scanner = Atom("storage")),
                                Keyword(name = StringKeyword, scanner = Atom("string")),
                                Keyword(name = StructKeyword, scanner = Atom("struct")),
                                Keyword(name = SuperKeyword, scanner = Atom("super")),
                                Keyword(
                                    name = SupportsKeyword,
                                    enabled = Never,
                                    scanner = Atom("supports")
                                ),
                                Keyword(
                                    name = SwitchKeyword,
                                    enabled = Never,
                                    scanner = Atom("switch")
                                ),
                                Keyword(name = ThisKeyword, scanner = Atom("this")),
                                Keyword(
                                    name = ThrowKeyword,
                                    enabled = Never,
                                    scanner = Atom("throw")
                                ),
                                Keyword(
                                    name = TransientKeyword,
                                    enabled = From("0.8.27"),
                                    reserved = Never,
                                    scanner = Atom("transient")
                                ),
                                Keyword(name = TrueKeyword, scanner = Atom("true")),
                                Keyword(name = TryKeyword, scanner = Atom("try")),
                                Keyword(
                                    name = TypeDefKeyword,
                                    enabled = Never,
                                    scanner = Atom("typedef")
                                ),
                                Keyword(name = TypeKeyword, scanner = Atom("type")),
                                Keyword(
                                    name = TypeOfKeyword,
                                    enabled = Never,
                                    scanner = Atom("typeof")
                                ),
                                Keyword(
                                    name = UfixedKeyword,
                                    scanner = Sequence([
                                        Atom("ufixed"),
                                        Optional(Choice([
                                            Sequence([
                                                Choice([
                                                    Atom("8"),
                                                    Atom("16"),
                                                    Atom("24"),
                                                    Atom("32"),
                                                    Atom("40"),
                                                    Atom("48"),
                                                    Atom("56"),
                                                    Atom("64"),
                                                    Atom("72"),
                                                    Atom("80"),
                                                    Atom("88"),
                                                    Atom("96"),
                                                    Atom("104"),
                                                    Atom("112"),
                                                    Atom("120"),
                                                    Atom("128"),
                                                    Atom("136"),
                                                    Atom("144"),
                                                    Atom("152"),
                                                    Atom("160"),
                                                    Atom("168"),
                                                    Atom("176")
                                                ]),
                                                Atom("x"),
                                                Choice([
                                                    Atom("8"),
                                                    Atom("16"),
                                                    Atom("24"),
                                                    Atom("32"),
                                                    Atom("40"),
                                                    Atom("48"),
                                                    Atom("56"),
                                                    Atom("64"),
                                                    Atom("72"),
                                                    Atom("80")
                                                ])
                                            ]),
                                            Choice([
                                                Atom("184x8"),
                                                Atom("184x16"),
                                                Atom("184x24"),
                                                Atom("184x32"),
                                                Atom("184x40"),
                                                Atom("184x48"),
                                                Atom("184x56"),
                                                Atom("184x64"),
                                                Atom("184x72"),
                                                Atom("192x8"),
                                                Atom("192x16"),
                                                Atom("192x24"),
                                                Atom("192x32"),
                                                Atom("192x40"),
                                                Atom("192x48"),
                                                Atom("192x56"),
                                                Atom("192x64"),
                                                Atom("200x8"),
                                                Atom("200x16"),
                                                Atom("200x24"),
                                                Atom("200x32"),
                                                Atom("200x40"),
                                                Atom("200x48"),
                                                Atom("200x56"),
                                                Atom("208x8"),
                                                Atom("208x16"),
                                                Atom("208x24"),
                                                Atom("208x32"),
                                                Atom("208x40"),
                                                Atom("208x48"),
                                                Atom("216x8"),
                                                Atom("216x16"),
                                                Atom("216x24"),
                                                Atom("216x32"),
                                                Atom("216x40"),
                                                Atom("224x8"),
                                                Atom("224x16"),
                                                Atom("224x24"),
                                                Atom("224x32"),
                                                Atom("232x8"),
                                                Atom("232x16"),
                                                Atom("232x24"),
                                                Atom("240x8"),
                                                Atom("240x16"),
                                                Atom("248x8")
                                            ]),
                                            Choice([
                                                Atom("184x80"),
                                                Atom("192x72"),
                                                Atom("192x80"),
                                                Atom("200x64"),
                                                Atom("200x72"),
                                                Atom("200x80"),
                                                Atom("208x56"),
                                                Atom("208x64"),
                                                Atom("208x72"),
                                                Atom("208x80"),
                                                Atom("216x48"),
                                                Atom("216x56"),
                                                Atom("216x64"),
                                                Atom("216x72"),
                                                Atom("216x80"),
                                                Atom("224x40"),
                                                Atom("224x48"),
                                                Atom("224x56"),
                                                Atom("224x64"),
                                                Atom("224x72"),
                                                Atom("224x80"),
                                                Atom("232x32"),
                                                Atom("232x40"),
                                                Atom("232x48"),
                                                Atom("232x56"),
                                                Atom("232x64"),
                                                Atom("232x72"),
                                                Atom("232x80"),
                                                Atom("240x24"),
                                                Atom("240x32"),
                                                Atom("240x40"),
                                                Atom("240x48"),
                                                Atom("240x56"),
                                                Atom("240x64"),
                                                Atom("240x72"),
                                                Atom("240x80"),
                                                Atom("248x16"),
                                                Atom("248x24"),
                                                Atom("248x32"),
                                                Atom("248x40"),
                                                Atom("248x48"),
                                                Atom("248x56"),
                                                Atom("248x64"),
                                                Atom("248x72"),
                                                Atom("248x80"),
                                                Atom("256x8"),
                                                Atom("256x16"),
                                                Atom("256x24"),
                                                Atom("256x32"),
                                                Atom("256x40"),
                                                Atom("256x48"),
                                                Atom("256x56"),
                                                Atom("256x64"),
                                                Atom("256x72"),
                                                Atom("256x80")
                                            ]),
                                            Sequence([
                                                Choice([
                                                    Atom("8"),
                                                    Atom("16"),
                                                    Atom("24"),
                                                    Atom("32"),
                                                    Atom("40"),
                                                    Atom("48"),
                                                    Atom("56"),
                                                    Atom("64"),
                                                    Atom("72"),
                                                    Atom("80"),
                                                    Atom("88"),
                                                    Atom("96"),
                                                    Atom("104"),
                                                    Atom("112"),
                                                    Atom("120"),
                                                    Atom("128"),
                                                    Atom("136"),
                                                    Atom("144"),
                                                    Atom("152"),
                                                    Atom("160"),
                                                    Atom("168"),
                                                    Atom("176"),
                                                    Atom("184"),
                                                    Atom("192"),
                                                    Atom("200"),
                                                    Atom("208"),
                                                    Atom("216"),
                                                    Atom("224"),
                                                    Atom("232"),
                                                    Atom("240"),
                                                    Atom("248"),
                                                    Atom("256")
                                                ]),
                                                Atom("x"),
                                                Choice([
                                                    Atom("0"),
                                                    Atom("1"),
                                                    Atom("2"),
                                                    Atom("3"),
                                                    Atom("4"),
                                                    Atom("5"),
                                                    Atom("6"),
                                                    Atom("7"),
                                                    Atom("9"),
                                                    Atom("10"),
                                                    Atom("11"),
                                                    Atom("12"),
                                                    Atom("13"),
                                                    Atom("14"),
                                                    Atom("15"),
                                                    Atom("17"),
                                                    Atom("18"),
                                                    Atom("19"),
                                                    Atom("20"),
                                                    Atom("21"),
                                                    Atom("22"),
                                                    Atom("23"),
                                                    Atom("25"),
                                                    Atom("26"),
                                                    Atom("27"),
                                                    Atom("28"),
                                                    Atom("29"),
                                                    Atom("30"),
                                                    Atom("31"),
                                                    Atom("33"),
                                                    Atom("34"),
                                                    Atom("35"),
                                                    Atom("36"),
                                                    Atom("37"),
                                                    Atom("38"),
                                                    Atom("39"),
                                                    Atom("41"),
                                                    Atom("42"),
                                                    Atom("43"),
                                                    Atom("44"),
                                                    Atom("45"),
                                                    Atom("46"),
                                                    Atom("47"),
                                                    Atom("49"),
                                                    Atom("50"),
                                                    Atom("51"),
                                                    Atom("52"),
                                                    Atom("53"),
                                                    Atom("54"),
                                                    Atom("55"),
                                                    Atom("57"),
                                                    Atom("58"),
                                                    Atom("59"),
                                                    Atom("60"),
                                                    Atom("61"),
                                                    Atom("62"),
                                                    Atom("63"),
                                                    Atom("65"),
                                                    Atom("66"),
                                                    Atom("67"),
                                                    Atom("68"),
                                                    Atom("69"),
                                                    Atom("70"),
                                                    Atom("71"),
                                                    Atom("73"),
                                                    Atom("74"),
                                                    Atom("75"),
                                                    Atom("76"),
                                                    Atom("77"),
                                                    Atom("78"),
                                                    Atom("79")
                                                ])
                                            ])
                                        ]))
                                    ])
                                ),
                                Keyword(
                                    name = UintKeyword,
                                    scanner = Sequence([
                                        Atom("uint"),
                                        Optional(Choice([
                                            Atom("8"),
                                            Atom("16"),
                                            Atom("24"),
                                            Atom("32"),
                                            Atom("40"),
                                            Atom("48"),
                                            Atom("56"),
                                            Atom("64"),
                                            Atom("72"),
                                            Atom("80"),
                                            Atom("88"),
                                            Atom("96"),
                                            Atom("104"),
                                            Atom("112"),
                                            Atom("120"),
                                            Atom("128"),
                                            Atom("136"),
                                            Atom("144"),
                                            Atom("152"),
                                            Atom("160"),
                                            Atom("168"),
                                            Atom("176"),
                                            Atom("184"),
                                            Atom("192"),
                                            Atom("200"),
                                            Atom("208"),
                                            Atom("216"),
                                            Atom("224"),
                                            Atom("232"),
                                            Atom("240"),
                                            Atom("248"),
                                            Atom("256")
                                        ]))
                                    ])
                                ),
                                Keyword(name = UncheckedKeyword, scanner = Atom("unchecked")),
                                Keyword(name = UsingKeyword, scanner = Atom("using")),
                                Keyword(
                                    name = VarKeyword,
                                    enabled = Never,
                                    scanner = Atom("var")
                                ),
                                Keyword(name = ViewKeyword, scanner = Atom("view")),
                                Keyword(name = VirtualKeyword, scanner = Atom("virtual")),
                                Keyword(name = WeeksKeyword, scanner = Atom("weeks")),
                                Keyword(name = WeiKeyword, scanner = Atom("wei")),
                                Keyword(name = WhileKeyword, scanner = Atom("while")),
                                Keyword(
                                    name = YearsKeyword,
                                    enabled = Never,
                                    scanner = Atom("years")
                                )
                            ]
                        ),
                        Topic(
                            title = "Punctuation",
                            items = [
                                Token(
                                    name = OpenParen,
                                    definitions = [TokenDefinition(scanner = Atom("("))]
                                ),
                                Token(
                                    name = CloseParen,
                                    definitions = [TokenDefinition(scanner = Atom(")"))]
                                ),
                                Token(
                                    name = OpenBracket,
                                    definitions = [TokenDefinition(scanner = Atom("["))]
                                ),
                                Token(
                                    name = CloseBracket,
                                    definitions = [TokenDefinition(scanner = Atom("]"))]
                                ),
                                Token(
                                    name = OpenBrace,
                                    definitions = [TokenDefinition(scanner = Atom("{"))]
                                ),
                                Token(
                                    name = CloseBrace,
                                    definitions = [TokenDefinition(scanner = Atom("}"))]
                                ),
                                Token(
                                    name = Comma,
                                    definitions = [TokenDefinition(scanner = Atom(","))]
                                ),
                                Token(
                                    name = Period,
                                    definitions = [TokenDefinition(scanner = Atom("."))]
                                ),
                                Token(
                                    name = QuestionMark,
                                    definitions = [TokenDefinition(scanner = Atom("?"))]
                                ),
                                Token(
                                    name = Semicolon,
                                    definitions = [TokenDefinition(scanner = Atom(";"))]
                                ),
                                Token(
                                    name = Colon,
                                    definitions = [TokenDefinition(scanner = Atom(":"))]
                                ),
                                Token(
                                    name = Equal,
                                    definitions = [TokenDefinition(scanner = Atom("="))]
                                ),
                                Token(
                                    name = EqualEqual,
                                    definitions = [TokenDefinition(scanner = Atom("=="))]
                                ),
                                Token(
                                    name = EqualGreaterThan,
                                    definitions = [TokenDefinition(scanner = Atom("=>"))]
                                ),
                                Token(
                                    name = Asterisk,
                                    definitions = [TokenDefinition(scanner = Atom("*"))]
                                ),
                                Token(
                                    name = AsteriskEqual,
                                    definitions = [TokenDefinition(scanner = Atom("*="))]
                                ),
                                Token(
                                    name = AsteriskAsterisk,
                                    definitions = [TokenDefinition(scanner = Atom("**"))]
                                ),
                                Token(
                                    name = Bar,
                                    definitions = [TokenDefinition(scanner = Atom("|"))]
                                ),
                                Token(
                                    name = BarEqual,
                                    definitions = [TokenDefinition(scanner = Atom("|="))]
                                ),
                                Token(
                                    name = BarBar,
                                    definitions = [TokenDefinition(scanner = Atom("||"))]
                                ),
                                Token(
                                    name = Ampersand,
                                    definitions = [TokenDefinition(scanner = Atom("&"))]
                                ),
                                Token(
                                    name = AmpersandEqual,
                                    definitions = [TokenDefinition(scanner = Atom("&="))]
                                ),
                                Token(
                                    name = AmpersandAmpersand,
                                    definitions = [TokenDefinition(scanner = Atom("&&"))]
                                ),
                                Token(
                                    name = LessThan,
                                    definitions = [TokenDefinition(scanner = Atom("<"))]
                                ),
                                Token(
                                    name = LessThanEqual,
                                    definitions = [TokenDefinition(scanner = Atom("<="))]
                                ),
                                Token(
                                    name = LessThanLessThan,
                                    definitions = [TokenDefinition(scanner = Atom("<<"))]
                                ),
                                Token(
                                    name = LessThanLessThanEqual,
                                    definitions = [TokenDefinition(scanner = Atom("<<="))]
                                ),
                                Token(
                                    name = GreaterThan,
                                    definitions = [TokenDefinition(scanner = Atom(">"))]
                                ),
                                Token(
                                    name = GreaterThanEqual,
                                    definitions = [TokenDefinition(scanner = Atom(">="))]
                                ),
                                Token(
                                    name = GreaterThanGreaterThan,
                                    definitions = [TokenDefinition(scanner = Atom(">>"))]
                                ),
                                Token(
                                    name = GreaterThanGreaterThanEqual,
                                    definitions = [TokenDefinition(scanner = Atom(">>="))]
                                ),
                                Token(
                                    name = GreaterThanGreaterThanGreaterThan,
                                    definitions = [TokenDefinition(scanner = Atom(">>>"))]
                                ),
                                Token(
                                    name = GreaterThanGreaterThanGreaterThanEqual,
                                    definitions = [TokenDefinition(scanner = Atom(">>>="))]
                                ),
                                Token(
                                    name = Plus,
                                    definitions = [TokenDefinition(scanner = Atom("+"))]
                                ),
                                Token(
                                    name = PlusEqual,
                                    definitions = [TokenDefinition(scanner = Atom("+="))]
                                ),
                                Token(
                                    name = PlusPlus,
                                    definitions = [TokenDefinition(scanner = Atom("++"))]
                                ),
                                Token(
                                    name = Minus,
                                    definitions = [TokenDefinition(scanner = Atom("-"))]
                                ),
                                Token(
                                    name = MinusEqual,
                                    definitions = [TokenDefinition(scanner = Atom("-="))]
                                ),
                                Token(
                                    name = MinusMinus,
                                    definitions = [TokenDefinition(scanner = Atom("--"))]
                                ),
                                Token(
                                    name = Slash,
                                    definitions = [TokenDefinition(scanner = Atom("/"))]
                                ),
                                Token(
                                    name = SlashEqual,
                                    definitions = [TokenDefinition(scanner = Atom("/="))]
                                ),
                                Token(
                                    name = Percent,
                                    definitions = [TokenDefinition(scanner = Atom("%"))]
                                ),
                                Token(
                                    name = PercentEqual,
                                    definitions = [TokenDefinition(scanner = Atom("%="))]
                                ),
                                Token(
                                    name = Bang,
                                    definitions = [TokenDefinition(scanner = Atom("!"))]
                                ),
                                Token(
                                    name = BangEqual,
                                    definitions = [TokenDefinition(scanner = Atom("!="))]
                                ),
                                Token(
                                    name = Caret,
                                    definitions = [TokenDefinition(scanner = Atom("^"))]
                                ),
                                Token(
                                    name = CaretEqual,
                                    definitions = [TokenDefinition(scanner = Atom("^="))]
                                ),
                                Token(
                                    name = Tilde,
                                    definitions = [TokenDefinition(scanner = Atom("~"))]
                                )
                            ]
                        ),
                        Topic(
                            title = "Trivia",
                            items = [
                                Trivia(
                                    name = Whitespace,
                                    scanner = OneOrMore(Choice([Atom(" "), Atom("\t")]))
                                ),
                                Trivia(
                                    name = EndOfLine,
                                    scanner = Choice([
                                        Atom("\n"),
                                        Sequence([Atom("\r"), Optional(Atom("\n"))])
                                    ])
                                ),
                                Trivia(
                                    name = SingleLineComment,
                                    category = RegularComment,
                                    scanner = Sequence([Atom("//"), ZeroOrMore(Not(['\r', '\n']))])
                                ),
                                Trivia(
                                    name = MultiLineComment,
                                    category = RegularComment,
                                    // https://stackoverflow.com/a/36328890
                                    scanner = Sequence([
                                        Atom("/*"),
                                        ZeroOrMore(Not(['*'])),
                                        OneOrMore(Atom("*")),
                                        ZeroOrMore(Sequence([
                                            Not(['/', '*']),
                                            ZeroOrMore(Not(['*'])),
                                            OneOrMore(Atom("*"))
                                        ])),
                                        Atom("/")
                                    ])
                                ),
                                Trivia(
                                    name = SingleLineNatSpecComment,
                                    category = NatSpecComment,
                                    // `////` is a regular comment
                                    scanner = Sequence([
                                        Atom("///"),
                                        Optional(Sequence([Not(['/', '\r', '\n']), ZeroOrMore(Not(['\r', '\n']))]))
                                    ])
                                ),
                                Trivia(
                                    name = MultiLineNatSpecComment,
                                    category = NatSpecComment,
                                    // https://stackoverflow.com/a/36328890
                                    scanner = Sequence([
                                        Atom("/**"),
                                        // `/**/` and `/***` are regular comments
                                        Not(['/', '*']),
                                        ZeroOrMore(Not(['*'])),
                                        OneOrMore(Atom("*")),
                                        ZeroOrMore(Sequence([
                                            Not(['/', '*']),
                                            ZeroOrMore(Not(['*'])),
                                            OneOrMore(Atom("*"))
                                        ])),
                                        Atom("/")
                                    ])
                                )
                            ]
                        )
                    ]
                ),
                Section(
                    title = "Definitions",
                    topics = [
                        Topic(
                            title = "Contracts",
                            items = [
                                Struct(
                                    name = ContractDefinition,
                                    documentable = true,
                                    fields = (
                                        abstract_keyword = Optional(
                                            reference = AbstractKeyword
                                        ),
                                        contract_keyword = Required(ContractKeyword),
                                        name = Required(Identifier),
                                        specifiers = Required(ContractSpecifiers),
                                        open_brace = Required(OpenBrace),
                                        members = Required(ContractMembers),
                                        close_brace = Required(CloseBrace)
                                    ),
                                    parser_options = ParserOptions(
                                        inline = false,
                                        verbatim = Code(
// Contracts are syntactically complex (for an LR parser) since the storage layout specifier
// has a trailing expression, which can have a trailing option call (`{ ... }`), which conflicts
// with the contract members block.
//
// In order to solve this we use a trailing expression that captures both the expression and the members,
// and then extract the members from it.
//
// Contracts are documentable: the rule below attaches the NatSpec comment to the parsed contract.
#[inline]
ContractDefinitionUndocumented: ContractDefinition = {
    // If no specifiers are present, we simply capture the members directly
    <abstract_keyword: (AbstractKeyword)?>  <contract_keyword: ContractKeyword>  <name: Identifier>  <open_brace: OpenBrace>  <members: ContractMembers>  <close_brace: CloseBrace>  => {
        new_contract_definition(abstract_keyword, contract_keyword, name, new_contract_specifiers(vec![]), open_brace, members, close_brace)
    },
    // If specifiers are present, we extract the trailing members from them
    <abstract_keyword: (AbstractKeyword)?>  <contract_keyword: ContractKeyword>  <name: Identifier>  <specifiers: ContractSpecifiersTrailingMembers>  => {
        let (specifiers, (open_brace, members, close_brace)) = specifiers;
        new_contract_definition(abstract_keyword, contract_keyword, name, specifiers, open_brace, members, close_brace)
    },
};
ContractDefinition: ContractDefinition = {
    <natspec_start: @L> <mut node: ContractDefinitionUndocumented> <natspec_end: @R> => {
        node.natspec = ctx.pop_natspec(natspec_start, natspec_end);
        node
    },
};
                                        )
                                    )
                                ),
                                Repeated(
                                    name = ContractSpecifiers,
                                    reference = ContractSpecifier,
                                    allow_empty = true,
                                    parser_options = ParserOptions(
                                        inline = false,
                                        verbatim = Code(
// In this case, we require at least one specifier, the case with zero is handled above.
// Note that the return type now includes the trailing members
ContractSpecifiersTrailingMembers: (ContractSpecifiers, (OpenBrace, ContractMembers, CloseBrace)) = {
    <mut contract_specifier: RepeatedAllowEmpty<<ContractSpecifier>>> <tail: ContractSpecifierTrailingMembers>  => {
        let (specifier, tail) = tail;
        contract_specifier.push(specifier);
        (new_contract_specifiers(contract_specifier), tail)
    },
};
ContractSpecifierTrailingMembers: (ContractSpecifier, (OpenBrace, ContractMembers, CloseBrace)) = {
    // Since there's no conflict with inheritance specifiers, we can parse them directly and
    // then parse the members
    <inheritance_specifier: InheritanceSpecifier> <open_brace: OpenBrace>  <members: ContractMembers>  <close_brace: CloseBrace>  => {
        (new_contract_specifier_inheritance_specifier(inheritance_specifier), (open_brace, members, close_brace))
    },
    // For storage layout specifiers, we need to extract the trailing members from them
    <storage_layout_specifier: StorageLayoutSpecifierTrailingMembers>  => {
        let (storage_layout_specifier, tail) = storage_layout_specifier;
        (new_contract_specifier_storage_layout_specifier(storage_layout_specifier), tail)
    },
};

StorageLayoutSpecifierTrailingMembers: (StorageLayoutSpecifier, (OpenBrace, ContractMembers, CloseBrace)) = {
    // Instead of parsing a regular Expression, we parse one that captures the trailing members
    <layout_keyword: LayoutKeyword>  <at_keyword: AtKeyword>  <expression: ExpressionTrailingMembers>  => {
        let (expr, tail) = expression;
        (new_storage_layout_specifier(layout_keyword, at_keyword, expr), tail)
    },
};

// An expression followed by contract members
// See the Expression rule for details
ExpressionTrailingMembers: (Expression, (OpenBrace, ContractMembers, CloseBrace)) = {
        <expression: Expression19<BracedContractMembers>>  => <>,
};
BracedContractMembers: (OpenBrace, ContractMembers, CloseBrace) = {
    <open_brace: OpenBrace>  <members: ContractMembers>  <close_brace: CloseBrace>  => (open_brace, members, close_brace),
};
                                        )
                                    )
                                ),
                                Enum(
                                    name = ContractSpecifier,
                                    variants = [
                                        EnumVariant(reference = InheritanceSpecifier),
                                        EnumVariant(
                                            reference = StorageLayoutSpecifier,
                                            enabled = From("0.8.29")
                                        )
                                    ]
                                ),
                                Struct(
                                    name = InheritanceSpecifier,
                                    fields = (
                                        is_keyword = Required(IsKeyword),
                                        types = Required(InheritanceTypes)
                                    )
                                ),
                                Separated(
                                    name = InheritanceTypes,
                                    reference = InheritanceType,
                                    separator = Comma
                                ),
                                Struct(
                                    name = InheritanceType,
                                    fields = (
                                        type_name = Required(IdentifierPath),
                                        arguments = Optional(reference = ArgumentsDeclaration)
                                    )
                                ),
                                Struct(
                                    name = StorageLayoutSpecifier,
                                    enabled = From("0.8.29"),
                                    fields = (
                                        layout_keyword = Required(LayoutKeyword),
                                        at_keyword = Required(AtKeyword),
                                        expression = Required(Expression)
                                    )
                                ),
                                Repeated(
                                    name = ContractMembers,
                                    reference = ContractMember,
                                    allow_empty = true
                                ),
                                Enum(
                                    name = ContractMember,
                                    variants = [
                                        EnumVariant(reference = UsingDirective),
                                        EnumVariant(reference = FunctionDefinition),
                                        EnumVariant(reference = ConstructorDefinition),
                                        EnumVariant(reference = ReceiveFunctionDefinition),
                                        EnumVariant(reference = FallbackFunctionDefinition),
                                        EnumVariant(reference = ModifierDefinition),
                                        EnumVariant(reference = StructDefinition),
                                        EnumVariant(reference = EnumDefinition),
                                        EnumVariant(reference = EventDefinition),
                                        EnumVariant(
                                            reference = ErrorDefinition,
                                            enabled = From("0.8.4")
                                        ),
                                        EnumVariant(
                                            reference = UserDefinedValueTypeDefinition,
                                            enabled = From("0.8.8")
                                        ),
                                        EnumVariant(reference = StateVariableDefinition)
                                    ]
                                )
                            ]
                        ),
                        Topic(
                            title = "Interfaces",
                            items = [
                                Struct(
                                    name = InterfaceDefinition,
                                    documentable = true,
                                    fields = (
                                        interface_keyword = Required(InterfaceKeyword),
                                        name = Required(Identifier),
                                        inheritance = Optional(reference = InheritanceSpecifier),
                                        open_brace = Required(OpenBrace),
                                        members = Required(InterfaceMembers),
                                        close_brace = Required(CloseBrace)
                                    )
                                ),
                                Repeated(
                                    name = InterfaceMembers,
                                    reference = ContractMember,
                                    allow_empty = true
                                )
                            ]
                        ),
                        Topic(
                            title = "Libraries",
                            items = [
                                Struct(
                                    name = LibraryDefinition,
                                    documentable = true,
                                    fields = (
                                        library_keyword = Required(LibraryKeyword),
                                        name = Required(Identifier),
                                        open_brace = Required(OpenBrace),
                                        members = Required(LibraryMembers),
                                        close_brace = Required(CloseBrace)
                                    )
                                ),
                                Repeated(
                                    name = LibraryMembers,
                                    reference = ContractMember,
                                    allow_empty = true
                                )
                            ]
                        ),
                        Topic(
                            title = "Structs",
                            items = [
                                Struct(
                                    name = StructDefinition,
                                    documentable = true,
                                    fields = (
                                        struct_keyword = Required(StructKeyword),
                                        name = Required(Identifier),
                                        open_brace = Required(OpenBrace),
                                        members = Required(StructMembers),
                                        close_brace = Required(CloseBrace)
                                    )
                                ),
                                Repeated(
                                    name = StructMembers,
                                    reference = StructMember,
                                    allow_empty = true
                                ),
                                Struct(
                                    name = StructMember,
                                    fields = (
                                        type_name = Required(TypeName),
                                        name = Required(Identifier),
                                        semicolon = Required(Semicolon)
                                    )
                                )
                            ]
                        ),
                        Topic(
                            title = "Enums",
                            items = [
                                Struct(
                                    name = EnumDefinition,
                                    documentable = true,
                                    fields = (
                                        enum_keyword = Required(EnumKeyword),
                                        name = Required(Identifier),
                                        open_brace = Required(OpenBrace),
                                        members = Required(EnumMembers),
                                        close_brace = Required(CloseBrace)
                                    )
                                ),
                                Separated(
                                    name = EnumMembers,
                                    reference = Identifier,
                                    separator = Comma,
                                    allow_empty = true
                                )
                            ]
                        ),
                        Topic(
                            title = "Constants",
                            items = [Struct(
                                name = ConstantDefinition,
                                documentable = true,
                                fields = (
                                    type_name = Required(TypeName),
                                    constant_keyword = Required(ConstantKeyword),
                                    name = Required(Identifier),
                                    equal = Required(Equal),
                                    value = Required(Expression),
                                    semicolon = Required(Semicolon)
                                )
                            )]
                        ),
                        Topic(
                            title = "State Variables",
                            items = [
                                Struct(
                                    name = StateVariableDefinition,
                                    documentable = true,
                                    fields = (
                                        type_name = Required(TypeName),
                                        attributes = Required(StateVariableAttributes),
                                        name = Required(Identifier),
                                        value = Optional(reference = StateVariableDefinitionValue),
                                        semicolon = Required(Semicolon)
                                    ),
                                    parser_options = ParserOptions(
                                        inline = false,
                                        verbatim = Code(
// State variable definitions have a conflict when used with function types, since some attributes
// can be both function type attributes and state variable attributes.
// For example in `function (uint a) internal internal foo;`, the first `internal` is a function type attribute,
// while the second `internal` is a state variable attribute.
//
// To disambiguate in these cases we need to count, everything from the second attribute onwards
// belongs to the state variable. This is very hard to do in LR(1) grammars, so we resort to letting
// the function type capture all compatible attributes, and then extract the trailing ones to use them in the state variable.
//
// This is done by splitting the state variable rules into two cases, one where any type is allowed, except function types
// that do not specify a return; and one where only function types without return are allowed.
//
// Another issue comes from the `error` keyword, since it's not reserved it can also be used as an identifier.
// This conflicts with state variables since `error foo...` could be the beginning of either an
// error definition or a state variable definition.
//
// To solve this we match against state variables where the type is exactly `error` as a special case.
//
// State variables are documentable: the rule below attaches the NatSpec comment to the parsed variable.
#[inline]
StateVariableDefinitionUndocumented: StateVariableDefinition = {
    // When allowing any type except function types without return, we can parse normally.
    // Note the `IdentifierPathNoError`, it avoids matching against `error` as an identifier.
    <type_name: TypeName1<FunctionTypeInternalReturn, IndexAccessPath<IdentifierPathNoError>>>  <attributes: StateVariableAttributes>  <name: Identifier>  <value: (StateVariableDefinitionValue)?>  <semicolon: Semicolon>  => new_state_variable_definition(<>),

    // Special case for `error` type
    <l:@L> L_ErrorKeyword_Unreserved <r:@R>  <attributes: StateVariableAttributes>  <name: Identifier>  <value: (StateVariableDefinitionValue)?>  <semicolon: Semicolon> => {
        let identifier = new_identifier(l..r, ctx.source);
        let iap = parser_helpers::new_index_access_path_from_separated_identifier_path(
            parser_helpers::new_separated_identifier_path_from_identifier(identifier)
        );
        let type_name = parser_helpers::new_type_name_index_access_path(iap, l, ctx);

        new_state_variable_definition(type_name, attributes, name, value, semicolon)
    },


    // If the function type has no return, then we don't directly parse state variable attributes, we only do it if
    // we see a special one (one that can be a state variable attribute but not a function type attribute).
    <mut function_type: FunctionTypeInternalNoReturn> <special_attributes: (<SpecialStateVariableAttribute> <StateVariableAttributes>)?> <name: Identifier>  <value: (StateVariableDefinitionValue)?>  <semicolon: Semicolon>  => {
        let mut extra_attributes = parser_helpers::extract_extra_attributes(&mut function_type, ctx);
        if let Some(special_attributes) = special_attributes {
            extra_attributes.push(special_attributes.0);
            extra_attributes.extend(special_attributes.1.elements);
        }
        new_state_variable_definition(new_type_name_function_type(function_type), new_state_variable_attributes(extra_attributes), name, value, semicolon)
    },
};
StateVariableDefinition: StateVariableDefinition = {
    <natspec_start: @L> <mut node: StateVariableDefinitionUndocumented> <natspec_end: @R> => {
        node.natspec = ctx.pop_natspec(natspec_start, natspec_end);
        node
    },
};

// Match an identifier path that, if it's a single element, is not `error`
IdentifierPathNoError: parser_helpers::SeparatedIdentifierPath = {
    // We either have any identifier with a tail (ie a period)
    <head: Identifier>  <tail: Repeated<IdentifierPathTailElement>>  => parser_helpers::new_separated_identifier_path_from_identifier_and_tail(<>),
    // or a single identifier that is not `error`
    <head: SomeIdentifier<"ErrorKeyword_Unreserved">>  => parser_helpers::new_separated_identifier_path_from_identifier(<>),
};

// These are the attributes that can appear in a state variable but not a function,
// they can work as a limit between these definitions.
SpecialStateVariableAttribute: StateVariableAttribute = {
        <override_specifier: OverrideSpecifier>  => new_state_variable_attribute_override_specifier(<>),
        <immutable_keyword: ImmutableKeyword>  => new_state_variable_attribute_immutable_keyword(<>),
        <transient_keyword: TransientKeyword>  => new_state_variable_attribute_transient_keyword(<>),
        <constant_keyword: ConstantKeyword>  => new_state_variable_attribute_constant_keyword(<>),
};
                                        )
                                    )
                                ),
                                Struct(
                                    name = StateVariableDefinitionValue,
                                    fields =
                                        (equal = Required(Equal), value = Required(Expression))
                                ),
                                Repeated(
                                    name = StateVariableAttributes,
                                    reference = StateVariableAttribute,
                                    allow_empty = true,
                                    // We inline this to resolve a simple conflict, since some of the attributes
                                    // are unreserved (can be identifiers) the parser needs to wait before actually reducing.
                                    parser_options = ParserOptions(inline = true)
                                ),
                                Enum(
                                    name = StateVariableAttribute,
                                    variants = [
                                        EnumVariant(reference = OverrideSpecifier),
                                        EnumVariant(reference = ConstantKeyword),
                                        EnumVariant(reference = InternalKeyword),
                                        EnumVariant(reference = PrivateKeyword),
                                        EnumVariant(reference = PublicKeyword),
                                        EnumVariant(reference = ImmutableKeyword),
                                        EnumVariant(
                                            reference = TransientKeyword,
                                            enabled = From("0.8.27")
                                        )
                                    ]
                                )
                            ]
                        ),
                        Topic(
                            title = "Functions",
                            items = [
                                Struct(
                                    name = FunctionDefinition,
                                    documentable = true,
                                    fields = (
                                        function_keyword = Required(FunctionKeyword),
                                        name = Required(FunctionName),
                                        parameters = Required(ParametersDeclaration),
                                        attributes = Required(FunctionAttributes),
                                        returns = Optional(reference = ReturnsDeclaration),
                                        body = Required(FunctionBody)
                                    )
                                ),
                                Enum(
                                    name = FunctionName,
                                    variants = [
                                        EnumVariant(reference = Identifier),
                                        EnumVariant(reference = FallbackKeyword),
                                        EnumVariant(reference = ReceiveKeyword)
                                    ]
                                ),
                                Struct(
                                    name = ParametersDeclaration,
                                    fields = (
                                        open_paren = Required(OpenParen),
                                        parameters = Required(Parameters),
                                        close_paren = Required(CloseParen)
                                    )
                                ),
                                Separated(
                                    name = Parameters,
                                    reference = Parameter,
                                    separator = Comma,
                                    allow_empty = true
                                ),
                                Struct(
                                    name = Parameter,
                                    fields = (
                                        type_name = Required(TypeName),
                                        storage_location = Optional(reference = StorageLocation),
                                        name = Optional(reference = Identifier)
                                    )
                                ),
                                Repeated(
                                    name = FunctionAttributes,
                                    reference = FunctionAttribute,
                                    allow_empty = true
                                ),
                                Enum(
                                    name = FunctionAttribute,
                                    variants = [
                                        EnumVariant(reference = ModifierInvocation),
                                        EnumVariant(reference = OverrideSpecifier),
                                        EnumVariant(reference = ExternalKeyword),
                                        EnumVariant(reference = InternalKeyword),
                                        EnumVariant(reference = PayableKeyword),
                                        EnumVariant(reference = PrivateKeyword),
                                        EnumVariant(reference = PublicKeyword),
                                        EnumVariant(reference = PureKeyword),
                                        EnumVariant(reference = ViewKeyword),
                                        EnumVariant(reference = VirtualKeyword)
                                    ]
                                ),
                                Struct(
                                    name = OverrideSpecifier,
                                    fields = (
                                        override_keyword = Required(OverrideKeyword),
                                        overridden = Optional(reference = OverridePathsDeclaration)
                                    )
                                ),
                                Struct(
                                    name = OverridePathsDeclaration,
                                    fields = (
                                        open_paren = Required(OpenParen),
                                        paths = Required(OverridePaths),
                                        close_paren = Required(CloseParen)
                                    )
                                ),
                                Separated(
                                    name = OverridePaths,
                                    reference = IdentifierPath,
                                    separator = Comma
                                ),
                                Struct(
                                    name = ReturnsDeclaration,
                                    fields = (
                                        returns_keyword = Required(ReturnsKeyword),
                                        variables = Required(ParametersDeclaration)
                                    )
                                ),
                                Enum(
                                    name = FunctionBody,
                                    variants = [
                                        EnumVariant(reference = Block),
                                        EnumVariant(reference = Semicolon)
                                    ]
                                ),
                                Struct(
                                    name = ConstructorDefinition,
                                    documentable = true,
                                    fields = (
                                        constructor_keyword = Required(ConstructorKeyword),
                                        parameters = Required(ParametersDeclaration),
                                        attributes = Required(ConstructorAttributes),
                                        body = Required(Block)
                                    )
                                ),
                                Repeated(
                                    name = ConstructorAttributes,
                                    reference = ConstructorAttribute,
                                    allow_empty = true
                                ),
                                Enum(
                                    name = ConstructorAttribute,
                                    variants = [
                                        EnumVariant(reference = ModifierInvocation),
                                        EnumVariant(reference = InternalKeyword),
                                        EnumVariant(reference = PayableKeyword),
                                        EnumVariant(reference = PublicKeyword)
                                    ]
                                ),
                                Struct(
                                    name = FallbackFunctionDefinition,
                                    documentable = true,
                                    fields = (
                                        fallback_keyword = Required(FallbackKeyword),
                                        parameters = Required(ParametersDeclaration),
                                        attributes = Required(FallbackFunctionAttributes),
                                        returns = Optional(reference = ReturnsDeclaration),
                                        body = Required(FunctionBody)
                                    )
                                ),
                                Repeated(
                                    name = FallbackFunctionAttributes,
                                    reference = FallbackFunctionAttribute,
                                    allow_empty = true
                                ),
                                Enum(
                                    name = FallbackFunctionAttribute,
                                    variants = [
                                        EnumVariant(reference = ModifierInvocation),
                                        EnumVariant(reference = OverrideSpecifier),
                                        EnumVariant(reference = ExternalKeyword),
                                        EnumVariant(reference = PayableKeyword),
                                        EnumVariant(reference = PureKeyword),
                                        EnumVariant(reference = ViewKeyword),
                                        EnumVariant(reference = VirtualKeyword)
                                    ]
                                ),
                                Struct(
                                    name = ReceiveFunctionDefinition,
                                    documentable = true,
                                    fields = (
                                        receive_keyword = Required(ReceiveKeyword),
                                        parameters = Required(ParametersDeclaration),
                                        attributes = Required(ReceiveFunctionAttributes),
                                        body = Required(FunctionBody)
                                    )
                                ),
                                Repeated(
                                    name = ReceiveFunctionAttributes,
                                    reference = ReceiveFunctionAttribute,
                                    allow_empty = true
                                ),
                                Enum(
                                    name = ReceiveFunctionAttribute,
                                    variants = [
                                        EnumVariant(reference = ModifierInvocation),
                                        EnumVariant(reference = OverrideSpecifier),
                                        EnumVariant(reference = ExternalKeyword),
                                        EnumVariant(reference = PayableKeyword),
                                        EnumVariant(reference = VirtualKeyword)
                                    ]
                                )
                            ]
                        ),
                        Topic(
                            title = "Modifiers",
                            items = [
                                Struct(
                                    name = ModifierDefinition,
                                    documentable = true,
                                    fields = (
                                        modifier_keyword = Required(ModifierKeyword),
                                        name = Required(Identifier),
                                        parameters = Optional(reference = ParametersDeclaration),
                                        attributes = Required(ModifierAttributes),
                                        body = Required(ModifierBody)
                                    )
                                ),
                                Repeated(
                                    name = ModifierAttributes,
                                    reference = ModifierAttribute,
                                    allow_empty = true
                                ),
                                Enum(
                                    name = ModifierAttribute,
                                    variants = [
                                        EnumVariant(reference = OverrideSpecifier, enabled = Till("0.9.0")),
                                        EnumVariant(reference = VirtualKeyword, enabled = Till("0.9.0"))
                                    ]
                                ),
                                Enum(
                                    name = ModifierBody,
                                    variants = [
                                        EnumVariant(reference = Block),
                                        EnumVariant(reference = Semicolon, enabled = Till("0.9.0"))
                                    ]
                                ),
                                Struct(
                                    name = ModifierInvocation,
                                    fields = (
                                        name = Required(IdentifierPath),
                                        arguments = Optional(reference = ArgumentsDeclaration)
                                    )
                                )
                            ]
                        ),
                        Topic(
                            title = "Events",
                            items = [
                                Struct(
                                    name = EventDefinition,
                                    documentable = true,
                                    fields = (
                                        event_keyword = Required(EventKeyword),
                                        name = Required(Identifier),
                                        parameters = Required(EventParametersDeclaration),
                                        anonymous_keyword = Optional(reference = AnonymousKeyword),
                                        semicolon = Required(Semicolon)
                                    )
                                ),
                                Struct(
                                    name = EventParametersDeclaration,
                                    fields = (
                                        open_paren = Required(OpenParen),
                                        parameters = Required(EventParameters),
                                        close_paren = Required(CloseParen)
                                    )
                                ),
                                Separated(
                                    name = EventParameters,
                                    reference = EventParameter,
                                    separator = Comma,
                                    allow_empty = true
                                ),
                                Struct(
                                    name = EventParameter,
                                    fields = (
                                        type_name = Required(TypeName),
                                        indexed_keyword = Optional(reference = IndexedKeyword),
                                        name = Optional(reference = Identifier)
                                    )
                                )
                            ]
                        ),
                        Topic(
                            title = "User Defined Value Types",
                            items = [Struct(
                                name = UserDefinedValueTypeDefinition,
                                enabled = From("0.8.8"),
                                fields = (
                                    type_keyword = Required(TypeKeyword),
                                    name = Required(Identifier),
                                    is_keyword = Required(IsKeyword),
                                    value_type = Required(ElementaryType),
                                    semicolon = Required(Semicolon)
                                )
                            )]
                        ),
                        Topic(
                            title = "Errors",
                            items = [
                                Struct(
                                    name = ErrorDefinition,
                                    documentable = true,
                                    enabled = From("0.8.4"),
                                    fields = (
                                        error_keyword = Required(ErrorKeyword),
                                        name = Required(Identifier),
                                        members = Required(ErrorParametersDeclaration),
                                        semicolon = Required(Semicolon)
                                    ),
                                    parser_options = ParserOptions(inline = true)
                                ),
                                Struct(
                                    name = ErrorParametersDeclaration,
                                    enabled = From("0.8.4"),
                                    fields = (
                                        open_paren = Required(OpenParen),
                                        parameters = Required(ErrorParameters),
                                        close_paren = Required(CloseParen)
                                    )
                                ),
                                Separated(
                                    name = ErrorParameters,
                                    reference = ErrorParameter,
                                    separator = Comma,
                                    enabled = From("0.8.4"),
                                    allow_empty = true
                                ),
                                Struct(
                                    name = ErrorParameter,
                                    enabled = From("0.8.4"),
                                    fields = (
                                        type_name = Required(TypeName),
                                        name = Optional(reference = Identifier)
                                    )
                                )
                            ]
                        )
                    ]
                ),
                Section(
                    title = "Types",
                    topics = [
                        Topic(
                            title = "Advanced Types",
                            items = [
                                Precedence(
                                    name = TypeName,
                                    precedence_expressions = [PrecedenceExpression(
                                        name = ArrayTypeName,
                                        operators = [PrecedenceOperator(
                                            model = Postfix,
                                            fields = (
                                                open_bracket = Required(OpenBracket),
                                                index = Optional(reference = Expression),
                                                close_bracket = Required(CloseBracket)
                                            )
                                        )]
                                    )],
                                    primary_expressions = [
                                        PrimaryExpression(reference = FunctionType),
                                        PrimaryExpression(reference = MappingType),
                                        PrimaryExpression(reference = ElementaryType),
                                        PrimaryExpression(reference = IdentifierPath)
                                    ],
                                    parser_options = ParserOptions(
                                        inline = false,
                                        verbatim = Code(
// TypeName has two peculiarities:
// 1. We need to parametrize the FunctionRule to allow StateVariableDefinition to disable FunctionTypes without returns.
//    Note that the ArrayTypeName doesn't respect this; most of these manual cases care about trailing constructs, as
//    soon as an extra `[]` is added, the ambiguities disappear.
// 2. A TypeName that can be represented as an `IndexAccessPath` can conflict with a `MemberAccess`, for example
//    `a.b[c]` can be either a member access over an identifier path, or array type, depending on what comes next.
//    This means we need to treat these constructs as IAPs for as long as possible, and only convert them to TypeNames
//    when it's certainly a type. `new_type_name_index_access_path` transforms an IAP into a TypeName.
//    However, since a IAP and an array type conflict, we need to make sure that array types are only matched against
//    base types that are not IAPs, hence the parametric IAPRule.
TypeName0<FunctionRule, IAPRule>: TypeName = {
    <function_type: FunctionRule> => new_type_name_function_type(<>),
    <mapping_type: MappingType>  => new_type_name_mapping_type(<>),
    <l:@L> <index_access_path: IAPRule> => parser_helpers::new_type_name_index_access_path(index_access_path, l, ctx),
};
TypeName1<FunctionRule, IAPRule>: TypeName = {
    <type_name: ArrayTypeName>  => new_type_name_array_type_name(<>),
    <type_name: TypeName0<FunctionRule, IAPRule>>  => <>,
};
TypeName: TypeName = {
    // A regular type can have any function type and an IAP
    <type_name: TypeName1<FunctionType, IndexAccessPath<SeparatedIdentifierPath>>>  => <>,
};

#[inline]
ArrayTypeName: ArrayTypeName = {
    // The base expression shouldn't end in a trailing IAP, if it does (like `a.b[c]`) it will be
    // handled by `new_type_name_index_access_path` above
    <type_name: TypeName1<FunctionType, NoIndexAccessPath>>  <open_bracket: OpenBracket>  <index: (Expression)?>  <close_bracket: CloseBracket>  => new_array_type_name(<>),
};

// An empty rule to disable IAPs
NoIndexAccessPath: parser_helpers::IndexAccessPath = {};
                                        )
                                    )
                                ),
                                Struct(
                                    name = FunctionType,
                                    fields = (
                                        function_keyword = Required(FunctionKeyword),
                                        parameters = Required(ParametersDeclaration),
                                        attributes = Required(FunctionTypeAttributes),
                                        returns = Optional(reference = ReturnsDeclaration)
                                    ),
                                    parser_options = ParserOptions(
                                        inline = false,
                                        verbatim = Code(
// The only reason to split FunctionType into two rules is to allow StateVariableDefinition
// to choose whether to allow FunctionTypes without returns or not.
// Note: This could be solved with macros, but is short enough to be explicit
FunctionType: FunctionType = {
    FunctionTypeInternalNoReturn => <>,
    FunctionTypeInternalReturn => <>,
};

FunctionTypeInternalNoReturn: FunctionType = {
    <function_keyword: FunctionKeyword>  <parameters: ParametersDeclaration>  <attributes: FunctionTypeAttributes>   => new_function_type(function_keyword, parameters, attributes, None),
};
FunctionTypeInternalReturn: FunctionType = {
    <function_keyword: FunctionKeyword>  <parameters: ParametersDeclaration>  <attributes: FunctionTypeAttributes>  <returns: ReturnsDeclaration>  => new_function_type(function_keyword, parameters, attributes, Some(returns)),

};
                                        )
                                    )
                                ),
                                Repeated(
                                    name = FunctionTypeAttributes,
                                    reference = FunctionTypeAttribute,
                                    allow_empty = true
                                ),
                                Enum(
                                    name = FunctionTypeAttribute,
                                    variants = [
                                        EnumVariant(reference = InternalKeyword),
                                        EnumVariant(reference = ExternalKeyword),
                                        EnumVariant(reference = PrivateKeyword),
                                        EnumVariant(reference = PublicKeyword),
                                        EnumVariant(reference = PureKeyword),
                                        EnumVariant(reference = ViewKeyword),
                                        EnumVariant(reference = PayableKeyword)
                                    ]
                                ),
                                Struct(
                                    name = MappingType,
                                    fields = (
                                        mapping_keyword = Required(MappingKeyword),
                                        open_paren = Required(OpenParen),
                                        key_type = Required(MappingKey),
                                        equal_greater_than = Required(EqualGreaterThan),
                                        value_type = Required(MappingValue),
                                        close_paren = Required(CloseParen)
                                    )
                                ),
                                Struct(
                                    name = MappingKey,
                                    fields = (
                                        key_type = Required(MappingKeyType),
                                        name = Optional(
                                            reference = Identifier,
                                            enabled = From("0.8.18")
                                        )
                                    )
                                ),
                                Enum(
                                    name = MappingKeyType,
                                    variants = [
                                        EnumVariant(reference = ElementaryType),
                                        EnumVariant(reference = IdentifierPath)
                                    ]
                                ),
                                Struct(
                                    name = MappingValue,
                                    fields = (
                                        type_name = Required(TypeName),
                                        name = Optional(
                                            reference = Identifier,
                                            enabled = From("0.8.18")
                                        )
                                    )
                                )
                            ]
                        ),
                        Topic(
                            title = "Elementary Types",
                            items = [
                                Enum(
                                    name = ElementaryType,
                                    variants = [
                                        EnumVariant(reference = BoolKeyword),
                                        EnumVariant(reference = StringKeyword),
                                        EnumVariant(reference = AddressType),
                                        EnumVariant(reference = BytesKeyword),
                                        EnumVariant(reference = IntKeyword),
                                        EnumVariant(reference = UintKeyword),
                                        EnumVariant(reference = FixedKeyword),
                                        EnumVariant(reference = UfixedKeyword)
                                    ]
                                ),
                                Struct(
                                    name = AddressType,
                                    fields = (
                                        address_keyword = Required(AddressKeyword),
                                        payable_keyword = Optional(
                                            reference = PayableKeyword
                                        )
                                    )
                                )
                            ]
                        )
                    ]
                ),
                Section(
                    title = "Statements",
                    topics = [
                        Topic(
                            title = "Blocks",
                            items = [
                                Struct(
                                    name = Block,
                                    fields = (
                                        open_brace = Required(OpenBrace),
                                        statements = Required(Statements),
                                        close_brace = Required(CloseBrace)
                                    )
                                ),
                                Repeated(
                                    name = Statements,
                                    reference = Statement,
                                    allow_empty = true
                                ),
                                Enum(
                                    name = Statement,
                                    variants = [
                                        EnumVariant(reference = IfStatement),
                                        EnumVariant(reference = ForStatement),
                                        EnumVariant(reference = WhileStatement),
                                        EnumVariant(reference = DoWhileStatement),
                                        EnumVariant(reference = ContinueStatement),
                                        EnumVariant(reference = BreakStatement),
                                        EnumVariant(reference = ReturnStatement),
                                        EnumVariant(reference = EmitStatement),
                                        EnumVariant(reference = TryStatement),
                                        EnumVariant(
                                            reference = RevertStatement,
                                            enabled = From("0.8.4")
                                        ),
                                        EnumVariant(reference = AssemblyStatement),
                                        EnumVariant(reference = Block),
                                        EnumVariant(reference = UncheckedBlock),
                                        EnumVariant(reference = VariableDeclarationStatement),
                                        EnumVariant(reference = ExpressionStatement)
                                    ],
                                    parser_options = ParserOptions(
                                        inline = false,
                                        verbatim = Code(
// There's two issues with `Statement`:
//
// This is a common problem in grammars[1]. To not reinvent the wheel we follow advice from
// LALRPOP community[2].
// Briefly, we parametrize statements on whether they allow a trailing else or not, forcing `else`s to attach to
// the innermost `if`` possible.
//
// [1]: https://en.wikipedia.org/wiki/Dangling_else
// [2]: https://github.com/lalrpop/lalrpop/issues/67#issuecomment-188951041
//
// On top of that, the `revert` keyword is unreserved, meaning that a variable declaration like
// `revert x = ...;` is valid.
// From the perspective of the parser there's an ambiguity when looking at a statement starting with `revert x ...`
//
// To solve it we introduce a special `VariableDeclarationStatement` that handles this case specifically,
// since both this and `RevertStatement` are inlined, the parser doesn't need to reduce until it has seen the
// entire statement.
_Statement<TrailingElse>: Statement = {
    <if_statement: IfStatement<TrailingElse>>  => new_statement_if_statement(<>),
    <for_statement: ForStatement<TrailingElse>>  => new_statement_for_statement(<>),
    <while_statement: WhileStatement<TrailingElse>>  => new_statement_while_statement(<>),
    <do_while_statement: DoWhileStatement>  => new_statement_do_while_statement(<>),
    <continue_statement: ContinueStatement>  => new_statement_continue_statement(<>),
    <break_statement: BreakStatement>  => new_statement_break_statement(<>),
    <return_statement: ReturnStatement>  => new_statement_return_statement(<>),
    <emit_statement: EmitStatement>  => new_statement_emit_statement(<>),
    <try_statement: TryStatement>  => new_statement_try_statement(<>),
    <revert_statement: RevertStatement>  => new_statement_revert_statement(<>),
    <assembly_statement: AssemblyStatement>  => new_statement_assembly_statement(<>),
    <block: Block>  => new_statement_block(<>),
    <unchecked_block: UncheckedBlock>  => new_statement_unchecked_block(<>),
    <variable_declaration_statement: VariableDeclarationStatementSpecialRevert>  => new_statement_variable_declaration_statement(<>),
    <expression_statement: ExpressionStatement>  => new_statement_expression_statement(<>),
};

// By default statements allow dangling `else`s
Statement = _Statement<"True">;

// A VariableDeclarationStatement that has a `revert` type as a special case, this allows
// to disambiguate between a revert statement and a variable declaration with type `revert`
//
// Note: They need to be inline together with `RevertStatement` to actually avoid shift/reduce conflicts
#[inline]
VariableDeclarationStatementSpecialRevert: VariableDeclarationStatement = {
    <target: VariableDeclarationTargetSpecialRevert>  <semicolon: Semicolon>  => new_variable_declaration_statement(<>),
};
#[inline]
VariableDeclarationTargetSpecialRevert: VariableDeclarationTarget = {
    <single_typed_declaration: SingleTypedDeclarationSpecialRevert>  => new_variable_declaration_target_single_typed_declaration(<>),
    <multi_typed_declaration: MultiTypedDeclaration>  => new_variable_declaration_target_multi_typed_declaration(<>),
};
#[inline]
SingleTypedDeclarationSpecialRevert: SingleTypedDeclaration = {
    <declaration: VariableDeclarationSpecialRevert>  <value: (VariableDeclarationValue)?>  => new_single_typed_declaration(<>),
};
#[inline]
VariableDeclarationSpecialRevert: VariableDeclaration = {
    // A regular type that is not `revert`
    //
    // Note: we're tempted to inline TypeNames, but they are recursive, that's why we extract the special case
    <type_name: TypeName1<FunctionType, IndexAccessPath<IdentifierPathNoRevert>>>  <storage_location: (StorageLocation)?>  <name: Identifier>  => new_variable_declaration(<>),
    // The special `revert` type
    <l:@L> L_RevertKeyword_Unreserved <r:@R>  <storage_location: (StorageLocation)?>  <name: Identifier>  => {
        let identifier = new_identifier(l..r, ctx.source);
        let iap = parser_helpers::new_index_access_path_from_separated_identifier_path(
            parser_helpers::new_separated_identifier_path_from_identifier(identifier)
        );
        let type_name = parser_helpers::new_type_name_index_access_path(iap, l, ctx);
        new_variable_declaration(type_name, storage_location, name)
    }
};

// An IdentifierPath that cannot be `revert`, used to disambiguate from the `revert` type
#[inline]
IdentifierPathNoRevert: parser_helpers::SeparatedIdentifierPath = {
    // We either have any identifier with a tail (ie a period)
    <head: Identifier> <tail: Repeated<IdentifierPathTailElement>>  => parser_helpers::new_separated_identifier_path_from_identifier_and_tail(<>),
    // or a single identifier that is not `revert`
    <head: SomeIdentifier<"RevertKeyword_Unreserved">>  => parser_helpers::new_separated_identifier_path_from_identifier(<>),
};
                                        )
                                    )
                                ),
                                Struct(
                                    name = UncheckedBlock,
                                    fields = (
                                        unchecked_keyword = Required(UncheckedKeyword),
                                        block = Required(Block)
                                    )
                                ),
                                Struct(
                                    name = ExpressionStatement,
                                    fields = (
                                        expression = Required(Expression),
                                        semicolon = Required(Semicolon)
                                    )
                                ),
                                Struct(
                                    name = AssemblyStatement,
                                    documentable = true,
                                    switch_lexical_context = Yul,
                                    fields = (
                                        assembly_keyword = Required(AssemblyKeyword),
                                        label = Optional(reference = YulStringLiteral),
                                        flags = Optional(
                                            reference = YulFlagsDeclaration,
                                            enabled = From("0.8.13")
                                        ),
                                        body = Required(YulBlock)
                                    )
                                )
                            ]
                        ),
                        Topic(
                            title = "Declaration Statements",
                            items = [
                                Struct(
                                    name = VariableDeclaration,
                                    fields = (
                                        type_name = Required(TypeName),
                                        storage_location = Optional(reference = StorageLocation),
                                        name = Required(Identifier)
                                    )
                                ),
                                Struct(
                                    name = VariableDeclarationStatement,
                                    fields = (
                                        target = Required(VariableDeclarationTarget),
                                        semicolon = Required(Semicolon)
                                    )
                                ),
                                Enum(
                                    name = VariableDeclarationTarget,
                                    variants = [
                                        EnumVariant(reference = SingleTypedDeclaration),
                                        EnumVariant(reference = MultiTypedDeclaration)
                                    ]
                                ),
                                Struct(
                                    name = SingleTypedDeclaration,
                                    fields = (
                                        declaration = Required(VariableDeclaration),
                                        value = Optional(reference = VariableDeclarationValue)
                                    )
                                ),
                                Struct(
                                    name = MultiTypedDeclaration,
                                    fields = (
                                        open_paren = Required(OpenParen),
                                        elements = Required(MultiTypedDeclarationElements),
                                        close_paren = Required(CloseParen),
                                        value = Required(VariableDeclarationValue)
                                    )
                                ),
                                Separated(
                                    name = MultiTypedDeclarationElements,
                                    reference = MultiTypedDeclarationElement,
                                    separator = Comma,
                                    parser_options = ParserOptions(
                                        inline = false,
                                        verbatim = Code(
// MultiTypedDeclaration conflict with tuple expression, for example, the following is ambiguous:
//
// |--------|  => Assignment expression
// |--|        => Tuple expression
// (,,) = foo;
// |--------|  => MultiTypedDeclaration
//
// In order to fix that, we give priority to assignment expressions, except an actual declaration (`uint bar`)
// is seen.
//
// Since they also share a prefix (`(,,,`) we need to have a common prefix rule to avoid reduce/reduce conflicts.
MultiTypedDeclarationElements: MultiTypedDeclarationElements = {
    <prefix: TuplePrefix> <differentiator: VariableDeclaration> <typed_tuple_deconstruction_element: (Comma <Separated<Comma, <MultiTypedDeclarationElement>>>)?>  => {
        let mut elements: Vec<_> = (0..prefix).map(|_| new_multi_typed_declaration_element(None)).collect();
        elements.push(new_multi_typed_declaration_element(Some(differentiator)));
        elements.extend(typed_tuple_deconstruction_element.unwrap_or(vec![]));
        new_multi_typed_declaration_elements(elements)
    },

};

// TuplePrefix counts how many leading commas we have in a tuple deconstruction or
// in a tuple expression, this helps avoid reduce/reduce conflicts
TuplePrefix: usize = {
    // Count how many commas we have at the start, each comma represents an unnamed element
    Comma  <rest: TuplePrefix>  => 1 + rest,
    => 0,
};
                                        )
                                    )
                                ),
                                Struct(
                                    name = MultiTypedDeclarationElement,
                                    fields = (member = Optional(reference = VariableDeclaration))
                                ),
                                Struct(
                                    name = VariableDeclarationValue,
                                    fields = (
                                        equal = Required(Equal),
                                        expression = Required(Expression)
                                    )
                                ),
                                Enum(
                                    name = StorageLocation,
                                    variants = [
                                        EnumVariant(reference = MemoryKeyword),
                                        EnumVariant(reference = StorageKeyword),
                                        EnumVariant(reference = CallDataKeyword)
                                    ]
                                )
                            ]
                        ),
                        Topic(
                            title = "Control Statements",
                            items = [
                                Struct(
                                    name = IfStatement,
                                    fields = (
                                        if_keyword = Required(IfKeyword),
                                        open_paren = Required(OpenParen),
                                        condition = Required(Expression),
                                        close_paren = Required(CloseParen),
                                        body = Required(Statement),
                                        else_branch = Optional(reference = ElseBranch)
                                    ),
                                    parser_options = ParserOptions(
                                        inline = false,
                                        verbatim = Code(
// As explained in the `Statement` rule, this solves the dangling else problem
IfStatement<TrailingElse>: IfStatement = {
    // IfStatement only allows `if`s without an else if TrailingElse == "True"
    <if_keyword: IfKeyword>  <open_paren: OpenParen>  <condition: Expression>  <close_paren: CloseParen>  <body: _Statement<"True">> if TrailingElse == "True"  => new_if_statement(<>, None),
    <if_keyword: IfKeyword>  <open_paren: OpenParen>  <condition: Expression>  <close_paren: CloseParen>  <body: _Statement<"False">>  <else_keyword: ElseKeyword>  <else_branch: _Statement<TrailingElse>>  => new_if_statement(if_keyword, open_paren, condition, close_paren, body, Some(new_else_branch(else_keyword, else_branch))),
};
                                        )
                                    )
                                ),
                                Struct(
                                    name = ElseBranch,
                                    fields = (
                                        else_keyword = Required(ElseKeyword),
                                        body = Required(Statement)
                                    )
                                ),
                                Struct(
                                    name = ForStatement,
                                    fields = (
                                        for_keyword = Required(ForKeyword),
                                        open_paren = Required(OpenParen),
                                        initialization = Required(ForStatementInitialization),
                                        condition = Required(ForStatementCondition),
                                        iterator = Optional(reference = Expression),
                                        close_paren = Required(CloseParen),
                                        body = Required(Statement)
                                    ),
                                    parser_options = ParserOptions(
                                        inline = false,
                                        verbatim = Code(
// As explained in the `Statement` rule, this solves the dangling else problem
//
// Since a `ForStatement` can have a trailing `Statement` we need to parametrize it as well
ForStatement<TrailingElse>: ForStatement = {
        <for_keyword: ForKeyword>  <open_paren: OpenParen>  <initialization: ForStatementInitialization>  <condition: ForStatementCondition>  <iterator: (Expression)?>  <close_paren: CloseParen>  <body: _Statement<TrailingElse>>  => new_for_statement(<>),
};
                                        )
                                    )
                                ),
                                Enum(
                                    name = ForStatementInitialization,
                                    variants = [
                                        EnumVariant(reference = VariableDeclarationStatement),
                                        EnumVariant(reference = ExpressionStatement),
                                        EnumVariant(reference = Semicolon)
                                    ]
                                ),
                                Enum(
                                    name = ForStatementCondition,
                                    variants = [
                                        EnumVariant(reference = ExpressionStatement),
                                        EnumVariant(reference = Semicolon)
                                    ]
                                ),
                                Struct(
                                    name = WhileStatement,
                                    fields = (
                                        while_keyword = Required(WhileKeyword),
                                        open_paren = Required(OpenParen),
                                        condition = Required(Expression),
                                        close_paren = Required(CloseParen),
                                        body = Required(Statement)
                                    ),
                                    parser_options = ParserOptions(
                                        inline = false,
                                        verbatim = Code(
// As explained in the `Statement` rule, this solves the dangling else problem
//
// Since a `WhileStatement` can have a trailing `Statement` we need to parametrize it as well
WhileStatement<TrailingElse>: WhileStatement = {
        <while_keyword: WhileKeyword>  <open_paren: OpenParen>  <condition: Expression>  <close_paren: CloseParen>  <body: _Statement<TrailingElse>>  => new_while_statement(<>),
};
                                        )
                                    )
                                ),
                                Struct(
                                    name = DoWhileStatement,
                                    fields = (
                                        do_keyword = Required(DoKeyword),
                                        body = Required(Statement),
                                        while_keyword = Required(WhileKeyword),
                                        open_paren = Required(OpenParen),
                                        condition = Required(Expression),
                                        close_paren = Required(CloseParen),
                                        semicolon = Required(Semicolon)
                                    )
                                ),
                                Struct(
                                    name = ContinueStatement,
                                    fields = (
                                        continue_keyword = Required(ContinueKeyword),
                                        semicolon = Required(Semicolon)
                                    )
                                ),
                                Struct(
                                    name = BreakStatement,
                                    fields = (
                                        break_keyword = Required(BreakKeyword),
                                        semicolon = Required(Semicolon)
                                    )
                                ),
                                Struct(
                                    name = ReturnStatement,
                                    fields = (
                                        return_keyword = Required(ReturnKeyword),
                                        expression = Optional(reference = Expression),
                                        semicolon = Required(Semicolon)
                                    )
                                ),
                                Struct(
                                    name = EmitStatement,
                                    fields = (
                                        emit_keyword = Required(EmitKeyword),
                                        event = Required(IdentifierPath),
                                        arguments = Required(ArgumentsDeclaration),
                                        semicolon = Required(Semicolon)
                                    )
                                )
                            ]
                        ),
                        Topic(
                            title = "Error Handling",
                            items = [
                                Struct(
                                    name = TryStatement,
                                    fields = (
                                        try_keyword = Required(TryKeyword),
                                        expression = Required(Expression),
                                        returns = Optional(reference = ReturnsDeclaration),
                                        body = Required(Block),
                                        catch_clauses = Required(CatchClauses)
                                    ),
                                    parser_options = ParserOptions(
                                        inline = false,
                                        verbatim = Code(
// A try statement conflicts with expressions since an expression can have named arguments (similar to a block)
// at the end. For example, if the parser sees `try foo { a` it doesn't know whether foo is an expression and it should
// start parsing a block (a reduce) or whether it should keep parsing a call options expression (a shift).
//
// We use expressions with a trailing block to solve this, and steal the block from there.
TryStatement: TryStatement = {
    // a `ReturnsDeclaration` acts as a disambiguator
    <try_keyword: TryKeyword>  <expression: Expression>  <returns: ReturnsDeclaration>  <body: Block>  <catch_clauses: CatchClauses>  => {
        new_try_statement(try_keyword, expression, Some(returns), body, catch_clauses)
    },
    <try_keyword: TryKeyword>  <expression: ExpressionTrailingBlock>   <catch_clauses: CatchClauses>  => {
        let (expr, body) = expression;
        new_try_statement(try_keyword, expr, None, body, catch_clauses)
    },
};

// An expression followed by a block
ExpressionTrailingBlock: (Expression, Block) = {
        <expression: Expression19<Block>>  => <>,
};
                                        )
                                    )
                                ),
                                Repeated(
                                    name = CatchClauses,
                                    reference = CatchClause
                                ),
                                Struct(
                                    name = CatchClause,
                                    fields = (
                                        catch_keyword = Required(CatchKeyword),
                                        error = Optional(reference = CatchClauseError),
                                        body = Required(Block)
                                    )
                                ),
                                Struct(
                                    name = CatchClauseError,
                                    fields = (
                                        name = Optional(reference = Identifier),
                                        parameters = Required(ParametersDeclaration)
                                    )
                                ),
                                Struct(
                                    name = RevertStatement,
                                    enabled = From("0.8.4"),
                                    fields = (
                                        revert_keyword = Required(RevertKeyword),
                                        error = Required(IdentifierPath),
                                        arguments = Required(ArgumentsDeclaration),
                                        semicolon = Required(Semicolon)
                                    ),
                                    // RevertStatement needs to be inline to disambiguate from VariableDeclarationStatement
                                    parser_options = ParserOptions(inline = true)
                                )
                            ]
                        )
                    ]
                ),
                Section(
                    title = "Expressions",
                    topics = [
                        Topic(
                            title = "Base Expressions",
                            items = [
                                Precedence(
                                    name = Expression,
                                    precedence_expressions = [
                                        PrecedenceExpression(
                                            name = AssignmentExpression,
                                            operators = [
                                                PrecedenceOperator(
                                                    model = BinaryRightAssociative,
                                                    fields = (operator = Required(Equal))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryRightAssociative,
                                                    fields = (operator = Required(BarEqual))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryRightAssociative,
                                                    fields = (operator = Required(PlusEqual))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryRightAssociative,
                                                    fields = (operator = Required(MinusEqual))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryRightAssociative,
                                                    fields = (operator = Required(CaretEqual))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryRightAssociative,
                                                    fields = (operator = Required(SlashEqual))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryRightAssociative,
                                                    fields = (operator = Required(PercentEqual))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryRightAssociative,
                                                    fields = (operator = Required(AsteriskEqual))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryRightAssociative,
                                                    fields = (operator = Required(AmpersandEqual))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryRightAssociative,
                                                    fields = (operator =
                                                        Required(LessThanLessThanEqual))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryRightAssociative,
                                                    fields = (operator =
                                                        Required(GreaterThanGreaterThanEqual))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryRightAssociative,
                                                    fields = (operator = Required(
                                                        GreaterThanGreaterThanGreaterThanEqual
                                                    ))
                                                )
                                            ]
                                        ),
                                        PrecedenceExpression(
                                            name = ConditionalExpression,
                                            operators = [PrecedenceOperator(
                                                model = Postfix,
                                                fields = (
                                                    question_mark = Required(QuestionMark),
                                                    true_expression = Required(Expression),
                                                    colon = Required(Colon),
                                                    false_expression = Required(Expression)
                                                )
                                            )]
                                        ),
                                        PrecedenceExpression(
                                            name = OrExpression,
                                            operators = [PrecedenceOperator(
                                                model = BinaryLeftAssociative,
                                                fields = (operator = Required(BarBar))
                                            )]
                                        ),
                                        PrecedenceExpression(
                                            name = AndExpression,
                                            operators = [PrecedenceOperator(
                                                model = BinaryLeftAssociative,
                                                fields = (operator = Required(AmpersandAmpersand))
                                            )]
                                        ),
                                        PrecedenceExpression(
                                            name = EqualityExpression,
                                            operators = [
                                                PrecedenceOperator(
                                                    model = BinaryLeftAssociative,
                                                    fields = (operator = Required(EqualEqual))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryLeftAssociative,
                                                    fields = (operator = Required(BangEqual))
                                                )
                                            ]
                                        ),
                                        PrecedenceExpression(
                                            name = InequalityExpression,
                                            operators = [
                                                PrecedenceOperator(
                                                    model = BinaryLeftAssociative,
                                                    fields = (operator = Required(LessThan))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryLeftAssociative,
                                                    fields = (operator = Required(GreaterThan))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryLeftAssociative,
                                                    fields = (operator = Required(LessThanEqual))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryLeftAssociative,
                                                    fields =
                                                        (operator = Required(GreaterThanEqual))
                                                )
                                            ]
                                        ),
                                        PrecedenceExpression(
                                            name = BitwiseOrExpression,
                                            operators = [PrecedenceOperator(
                                                model = BinaryLeftAssociative,
                                                fields = (operator = Required(Bar))
                                            )]
                                        ),
                                        PrecedenceExpression(
                                            name = BitwiseXorExpression,
                                            operators = [PrecedenceOperator(
                                                model = BinaryLeftAssociative,
                                                fields = (operator = Required(Caret))
                                            )]
                                        ),
                                        PrecedenceExpression(
                                            name = BitwiseAndExpression,
                                            operators = [PrecedenceOperator(
                                                model = BinaryLeftAssociative,
                                                fields = (operator = Required(Ampersand))
                                            )]
                                        ),
                                        PrecedenceExpression(
                                            name = ShiftExpression,
                                            operators = [
                                                PrecedenceOperator(
                                                    model = BinaryLeftAssociative,
                                                    fields =
                                                        (operator = Required(LessThanLessThan))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryLeftAssociative,
                                                    fields = (operator =
                                                        Required(GreaterThanGreaterThan))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryLeftAssociative,
                                                    fields = (operator = Required(
                                                        GreaterThanGreaterThanGreaterThan
                                                    ))
                                                )
                                            ]
                                        ),
                                        PrecedenceExpression(
                                            name = AdditiveExpression,
                                            operators = [
                                                PrecedenceOperator(
                                                    model = BinaryLeftAssociative,
                                                    fields = (operator = Required(Plus))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryLeftAssociative,
                                                    fields = (operator = Required(Minus))
                                                )
                                            ]
                                        ),
                                        PrecedenceExpression(
                                            name = MultiplicativeExpression,
                                            operators = [
                                                PrecedenceOperator(
                                                    model = BinaryLeftAssociative,
                                                    fields = (operator = Required(Asterisk))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryLeftAssociative,
                                                    fields = (operator = Required(Slash))
                                                ),
                                                PrecedenceOperator(
                                                    model = BinaryLeftAssociative,
                                                    fields = (operator = Required(Percent))
                                                )
                                            ]
                                        ),
                                        PrecedenceExpression(
                                            name = ExponentiationExpression,
                                            operators = [
                                                PrecedenceOperator(
                                                    model = BinaryRightAssociative,
                                                    fields =
                                                        (operator = Required(AsteriskAsterisk))
                                                )
                                            ]
                                        ),
                                        PrecedenceExpression(
                                            name = PostfixExpression,
                                            operators = [
                                                PrecedenceOperator(
                                                    model = Postfix,
                                                    fields = (operator = Required(PlusPlus))
                                                ),
                                                PrecedenceOperator(
                                                    model = Postfix,
                                                    fields = (operator = Required(MinusMinus))
                                                )
                                            ]
                                        ),
                                        PrecedenceExpression(
                                            name = PrefixExpression,
                                            operators = [
                                                PrecedenceOperator(
                                                    model = Prefix,
                                                    fields = (operator = Required(PlusPlus))
                                                ),
                                                PrecedenceOperator(
                                                    model = Prefix,
                                                    fields = (operator = Required(MinusMinus))
                                                ),
                                                PrecedenceOperator(
                                                    model = Prefix,
                                                    fields = (operator = Required(Tilde))
                                                ),
                                                PrecedenceOperator(
                                                    model = Prefix,
                                                    fields = (operator = Required(Bang))
                                                ),
                                                PrecedenceOperator(
                                                    model = Prefix,
                                                    fields = (operator = Required(Minus))
                                                ),
                                                PrecedenceOperator(
                                                    model = Prefix,
                                                    fields = (operator = Required(DeleteKeyword))
                                                )
                                            ]
                                        ),
                                        PrecedenceExpression(
                                            name = FunctionCallExpression,
                                            operators = [PrecedenceOperator(
                                                model = Postfix,
                                                fields =
                                                    (arguments = Required(ArgumentsDeclaration))
                                            )]
                                        ),
                                        PrecedenceExpression(
                                            name = CallOptionsExpression,
                                            operators = [PrecedenceOperator(
                                                model = Postfix,
                                                fields = (
                                                    open_brace = Required(OpenBrace),
                                                    options = Required(CallOptions),
                                                    close_brace = Required(CloseBrace)
                                                )
                                            )]
                                        ),
                                        PrecedenceExpression(
                                            name = MemberAccessExpression,
                                            operators = [PrecedenceOperator(
                                                model = Postfix,
                                                fields = (
                                                    period = Required(Period),
                                                    member = Required(IdentifierPathElement)
                                                )
                                            )]
                                        ),
                                        PrecedenceExpression(
                                            name = IndexAccessExpression,
                                            operators = [PrecedenceOperator(
                                                model = Postfix,
                                                fields = (
                                                    open_bracket = Required(OpenBracket),
                                                    start = Optional(reference = Expression),
                                                    end = Optional(reference = IndexAccessEnd),
                                                    close_bracket = Required(CloseBracket)
                                                )
                                            )]
                                        )
                                    ],
                                    primary_expressions = [
                                        PrimaryExpression(reference = NewExpression),
                                        PrimaryExpression(reference = TupleExpression),
                                        PrimaryExpression(
                                            reference = TypeExpression
                                        ),
                                        PrimaryExpression(reference = ArrayExpression),
                                        PrimaryExpression(reference = HexNumberExpression),
                                        PrimaryExpression(reference = DecimalNumberExpression),
                                        PrimaryExpression(reference = StringExpression),
                                        PrimaryExpression(reference = ElementaryType),
                                        PrimaryExpression(
                                            reference = PayableKeyword
                                        ),
                                        PrimaryExpression(reference = ThisKeyword),
                                        PrimaryExpression(reference = SuperKeyword),
                                        PrimaryExpression(reference = TrueKeyword),
                                        PrimaryExpression(reference = FalseKeyword),
                                        PrimaryExpression(reference = Identifier)
                                    ],
                                    parser_options = ParserOptions(
                                        inline = false,
                                        verbatim = Code(
// Expression has a lot of tricky cases:
// 1. There's conflicts with `TypeName`, for example `a.b[c]` can be either a member access over an identifier path, or
//    an array type, depending on what comes next. As explained on the `TypeName` rule, we need to delay reduction of
//    these constructs as long as possible, only converting them to `Expression` at new_expression_index_access_path.
//    Note: That there's no `ElementaryType` rule, it's handled as an IAP
// 2. But this creates another problem, since we still want to have `MemberAccess` and `IndexAccess` as expressions,
//    but now they conflict with IAP; for example, `a.b` can be either a member access or an IAP, therefore we have to
//    disable member access and index access over IAPs that can be types, we do this by parametrizing the
//    `IndexAccessPathRule`
// 3. Also, new expressions are problematic, since they have a trailing `TypeName`, allowing this example to be parsed
//    in two different ambiguous ways:
//
//        |--------| => IndexAccessExpression
//        |-----|    => NewExpression
//            |-|    => TypeName
//        new foo[]
//            |---|  => TypeName (an array type)
//        |-------|  => NewExpression
//
//    We want to fix this by giving priority to the internal typename, therefore we parametrize over `NewExpressionRule`
//    disallowing `MemberAccess` and `IndexAccess` over new expressions.
// 4. `Expression` are often at a trailing position, for example in storage layout specifiers,
//    to facilitate fixing ambiguities in those cases, we allow `Expression` to be parametrized over a trailing element,
//    that will be matched against when possible, and lifted up through the recursion.
//    This seems to not have any effect, but it allows the parser to postpone reductions.
// 5. Finally, expressions have multiple precedence levels and associativity, we handle this explicitely here.
Expression0<IndexAccessPathRule, NewExpressionRule>: Expression = {
    // The Rule used here is parametric
    <index_access_path: IndexAccessPathRule> => parser_helpers::new_expression_index_access_path(<>),
    // The Rule used here is parametric
    <new_expression: NewExpressionRule> => new_expression_new_expression(<>),
    <tuple_expression: TupleExpression>  => new_expression_tuple_expression(<>),
    <type_expression: TypeExpression>  => new_expression_type_expression(<>),
    <array_expression: ArrayExpression>  => new_expression_array_expression(<>),
    <hex_number_expression: HexNumberExpression>  => new_expression_hex_number_expression(<>),
    <decimal_number_expression: DecimalNumberExpression>  => new_expression_decimal_number_expression(<>),
    <string_expression: StringExpression>  => new_expression_string_expression(<>),
    <payable_keyword: PayableKeyword>  => new_expression_payable_keyword(<>),
    <this_keyword: ThisKeyword>  => new_expression_this_keyword(<>),
    <super_keyword: SuperKeyword>  => new_expression_super_keyword(<>),
    <true_keyword: TrueKeyword>  => new_expression_true_keyword(<>),
    <false_keyword: FalseKeyword>  => new_expression_false_keyword(<>),
};

// An IAP that doesn't match anything
NoIndexAccessPath_Expr: parser_helpers::IndexAccessPath = {};

// We simplifiy all these levels of expressions into a single one, there's no need
// for precedence here
Expression1<IndexAccessPathRule, NewExpressionRule>: Expression = {
    // When parsing an index acces expression, the sub expression shouldn't trail in an index access path
    // Nor should it trail on a NewExpression
    <expression: Expression1<NoIndexAccessPath_Expr, NoNewExpression>>  <open_bracket: OpenBracket>  <start: (Expression)?>  <end: (IndexAccessEnd)?>  <close_bracket: CloseBracket>  => new_expression_index_access_expression(new_index_access_expression(<>)),
    // When parsing a member access expression, the sub expression shouldn't trail in a path
    // Nor should it trail on a NewExpression
    <expression: Expression1<IndexAccessPath<NoIdentPath>, NoNewExpression>>  <period: Period>  <member: IdentifierPathElement>  => new_expression_member_access_expression(new_member_access_expression(<>)),

    // Both the braces and the arguments declaration serve as markers for disambiguation, therefore
    // resetting the parametric rules.
    <expression: Expression1<IndexAccessPath<SeparatedIdentifierPath>, NewExpression>>  <open_brace: OpenBrace>  <options: CallOptions>  <close_brace: CloseBrace>  => new_expression_call_options_expression(new_call_options_expression(<>)),
    <expression: Expression1<IndexAccessPath<SeparatedIdentifierPath>, NewExpression>>  <arguments: ArgumentsDeclaration>  => new_expression_function_call_expression(new_function_call_expression(<>)),

    <expression: Expression0<IndexAccessPathRule, NewExpressionRule>>  => <>,
};

// A Matcher for an empty NewExpression
NoNewExpression: NewExpression = {};

// Tail is a rule identifying what comes after the expression, whatever is captured is added to the tuple result
Expression5<Tail>: (Expression, Tail) = {
    <expression_prefix_expression_operator: Expression_PrefixExpression_Operator>  <expression: Expression5<Tail>>  => {
        let (expr, tail) = expression;
        (new_expression_prefix_expression(new_prefix_expression(expression_prefix_expression_operator, expr)), tail)
    },

    // A tail can appear just after a postfix or primary expression
    <expression: Expression1<IndexAccessPath<SeparatedIdentifierPath>, NewExpression>> <tail: Tail> => (expression, tail),
};
Expression6<Tail>: (Expression, Tail) = {
    // This is the only other postfix expression that can overwrite a trailing element
    // Note that the recursive call expects no tail at all
    <expression: Expression6<EmptyTail>>  <expression_postfix_expression_operator: Expression_PostfixExpression_Operator> <tail: Tail>  => {
        // This is monomorphized by LALRPOP, so we can't really fix this
        #[allow(clippy::ignored_unit_patterns)]
        let (expr, _) = expression;
        (new_expression_postfix_expression(new_postfix_expression(expr, expression_postfix_expression_operator)), tail)
    },

    <expression: Expression5<Tail>>  => <>,
};
Expression7<Tail>: (Expression, Tail) = {
    // Note that only the right recursive rule matches a tail, the left recursive expects no tail
    <expression: Expression6<EmptyTail>>  <operator: AsteriskAsterisk>  <expression_2: Expression7<Tail>>  => {
        #[allow(clippy::ignored_unit_patterns)]
        let (e, _) = expression;
        let (e2, tail) = expression_2;
        (new_expression_exponentiation_expression(new_exponentiation_expression(e, operator, e2)), tail)
    },

    <expression: Expression6<Tail>>  => <>,
};
Expression8<Tail>: (Expression, Tail) = {
    <expression: Expression8<EmptyTail>>  <expression_multiplicative_expression_operator: Expression_MultiplicativeExpression_Operator>  <expression_2: Expression7<Tail>>  => {
        #[allow(clippy::ignored_unit_patterns)]
        let (e, _) = expression;
        let (e2, tail) = expression_2;
        (new_expression_multiplicative_expression(new_multiplicative_expression(e, expression_multiplicative_expression_operator, e2)), tail)
    },

    <expression: Expression7<Tail>>  => <>,
};
Expression9<Tail>: (Expression, Tail) = {
    <expression: Expression9<EmptyTail>>  <expression_additive_expression_operator: Expression_AdditiveExpression_Operator>  <expression_2: Expression8<Tail>>  => {
        #[allow(clippy::ignored_unit_patterns)]
        let (e, _) = expression;
        let (e2, tail) = expression_2;
        (new_expression_additive_expression(new_additive_expression(e, expression_additive_expression_operator, e2)), tail)
    },

    <expression: Expression8<Tail>>  => <>,
};
Expression10<Tail>: (Expression, Tail) = {
    <expression: Expression10<EmptyTail>>  <expression_shift_expression_operator: Expression_ShiftExpression_Operator>  <expression_2: Expression9<Tail>>  => {
        #[allow(clippy::ignored_unit_patterns)]
        let (e, _) = expression;
        let (e2, tail) = expression_2;
        (new_expression_shift_expression(new_shift_expression(e, expression_shift_expression_operator, e2)), tail)
    },

    <expression: Expression9<Tail>>  => <>,
};
Expression11<Tail>: (Expression, Tail) = {
    <expression: Expression11<EmptyTail>>  <operator: Ampersand>  <expression_2: Expression10<Tail>>  => {
        #[allow(clippy::ignored_unit_patterns)]
        let (e, _) = expression;
        let (e2, tail) = expression_2;
        (new_expression_bitwise_and_expression(new_bitwise_and_expression(e, operator, e2)), tail)
    },

    <expression: Expression10<Tail>>  => <>,
};
Expression12<Tail>: (Expression, Tail) = {
    <expression: Expression12<EmptyTail>>  <operator: Caret>  <expression_2: Expression11<Tail>>  => {
        #[allow(clippy::ignored_unit_patterns)]
        let (e, _) = expression;
        let (e2, tail) = expression_2;
        (new_expression_bitwise_xor_expression(new_bitwise_xor_expression(e, operator, e2)), tail)
    },

    <expression: Expression11<Tail>>  => <>,
};
Expression13<Tail>: (Expression, Tail) = {
    <expression: Expression13<EmptyTail>>  <operator: Bar>  <expression_2: Expression12<Tail>>  => {
        #[allow(clippy::ignored_unit_patterns)]
        let (e, _) = expression;
        let (e2, tail) = expression_2;
        (new_expression_bitwise_or_expression(new_bitwise_or_expression(e, operator, e2)), tail)
    },

    <expression: Expression12<Tail>>  => <>,
};
Expression14<Tail>: (Expression, Tail) = {
    <expression: Expression14<EmptyTail>>  <expression_inequality_expression_operator: Expression_InequalityExpression_Operator>  <expression_2: Expression13<Tail>>  => {
        #[allow(clippy::ignored_unit_patterns)]
        let (e, _) = expression;
        let (e2, tail) = expression_2;
        (new_expression_inequality_expression(new_inequality_expression(e, expression_inequality_expression_operator, e2)), tail)
    },

    <expression: Expression13<Tail>>  => <>,
};
Expression15<Tail>: (Expression, Tail) = {
    <expression: Expression15<EmptyTail>>  <expression_equality_expression_operator: Expression_EqualityExpression_Operator>  <expression_2: Expression14<Tail>>  => {
        #[allow(clippy::ignored_unit_patterns)]
        let (e, _) = expression;
        let (e2, tail) = expression_2;
        (new_expression_equality_expression(new_equality_expression(e, expression_equality_expression_operator, e2)), tail)
    },

    <expression: Expression14<Tail>>  => <>,
};
Expression16<Tail>: (Expression, Tail) = {
    <expression: Expression16<EmptyTail>>  <operator: AmpersandAmpersand>  <expression_2: Expression15<Tail>>  => {
        #[allow(clippy::ignored_unit_patterns)]
        let (e, _) = expression;
        let (e2, tail) = expression_2;
        (new_expression_and_expression(new_and_expression(e, operator, e2)), tail)
    },

    <expression: Expression15<Tail>>  => <>,
};
Expression17<Tail>: (Expression, Tail) = {
    <expression: Expression17<EmptyTail>>  <operator: BarBar>  <expression_2: Expression16<Tail>>  => {
        #[allow(clippy::ignored_unit_patterns)]
        let (e, _) = expression;
        let (e2, tail) = expression_2;
        (new_expression_or_expression(new_or_expression(e, operator, e2)), tail)
    },

    <expression: Expression16<Tail>>  => <>,
};
Expression19<Tail>: (Expression, Tail) = {
    <expression: Expression17<EmptyTail>>  <question_mark: QuestionMark>  <true_expression: Expression19<EmptyTail>>  <colon: Colon>  <false_expression: Expression19<Tail>>  => {
        #[allow(clippy::ignored_unit_patterns)]
        let (cond_expr, _) = expression;
        #[allow(clippy::ignored_unit_patterns)]
        let (true_expr, _) = true_expression;
        let (false_expr, tail) = false_expression;
        (new_expression_conditional_expression(new_conditional_expression(cond_expr, question_mark, true_expr, colon, false_expr)), tail)
    },

    <expression: Expression17<EmptyTail>>  <expression_assignment_expression_operator: Expression_AssignmentExpression_Operator>  <expression_2: Expression19<Tail>>  => {
        #[allow(clippy::ignored_unit_patterns)]
        let (e, _) = expression;
        let (e2, tail) = expression_2;
        (new_expression_assignment_expression(new_assignment_expression(e, expression_assignment_expression_operator, e2)), tail)
    },

    <expression: Expression17<Tail>>  => <>,
};

Expression: Expression = {
    // By default, we expect no tail
    <expression: Expression19<EmptyTail>>  => expression.0,
};

// An empty tail is the default behaviour
EmptyTail: () = {
    () => (),
};

// The different operators are used like choices, and wrapped accordingly
Expression_PrefixExpression_Operator: Expression_PrefixExpression_Operator = {
    <operator: PlusPlus>  => new_expression_prefix_expression_operator_plus_plus(<>),
    <operator: MinusMinus>  => new_expression_prefix_expression_operator_minus_minus(<>),
    <operator: Tilde>  => new_expression_prefix_expression_operator_tilde(<>),
    <operator: Bang>  => new_expression_prefix_expression_operator_bang(<>),
    <operator: Minus>  => new_expression_prefix_expression_operator_minus(<>),
    <operator: DeleteKeyword>  => new_expression_prefix_expression_operator_delete_keyword(<>),
};
Expression_PostfixExpression_Operator: Expression_PostfixExpression_Operator = {
    <operator: PlusPlus>  => new_expression_postfix_expression_operator_plus_plus(<>),
    <operator: MinusMinus>  => new_expression_postfix_expression_operator_minus_minus(<>),
};
Expression_MultiplicativeExpression_Operator: Expression_MultiplicativeExpression_Operator = {
    <operator: Asterisk>  => new_expression_multiplicative_expression_operator_asterisk(<>),
    <operator: Slash>  => new_expression_multiplicative_expression_operator_slash(<>),
    <operator: Percent>  => new_expression_multiplicative_expression_operator_percent(<>),
};
Expression_AdditiveExpression_Operator: Expression_AdditiveExpression_Operator = {
    <operator: Plus>  => new_expression_additive_expression_operator_plus(<>),
    <operator: Minus>  => new_expression_additive_expression_operator_minus(<>),
};
Expression_ShiftExpression_Operator: Expression_ShiftExpression_Operator = {
    <operator: LessThanLessThan>  => new_expression_shift_expression_operator_less_than_less_than(<>),
    <operator: GreaterThanGreaterThan>  => new_expression_shift_expression_operator_greater_than_greater_than(<>),
    <operator: GreaterThanGreaterThanGreaterThan>  => new_expression_shift_expression_operator_greater_than_greater_than_greater_than(<>),
};
Expression_InequalityExpression_Operator: Expression_InequalityExpression_Operator = {
    <operator: LessThan>  => new_expression_inequality_expression_operator_less_than(<>),
    <operator: GreaterThan>  => new_expression_inequality_expression_operator_greater_than(<>),
    <operator: LessThanEqual>  => new_expression_inequality_expression_operator_less_than_equal(<>),
    <operator: GreaterThanEqual>  => new_expression_inequality_expression_operator_greater_than_equal(<>),
};
Expression_EqualityExpression_Operator: Expression_EqualityExpression_Operator = {
    <operator: EqualEqual>  => new_expression_equality_expression_operator_equal_equal(<>),
    <operator: BangEqual>  => new_expression_equality_expression_operator_bang_equal(<>),
};
Expression_AssignmentExpression_Operator: Expression_AssignmentExpression_Operator = {
    <operator: Equal>  => new_expression_assignment_expression_operator_equal(<>),
    <operator: BarEqual>  => new_expression_assignment_expression_operator_bar_equal(<>),
    <operator: PlusEqual>  => new_expression_assignment_expression_operator_plus_equal(<>),
    <operator: MinusEqual>  => new_expression_assignment_expression_operator_minus_equal(<>),
    <operator: CaretEqual>  => new_expression_assignment_expression_operator_caret_equal(<>),
    <operator: SlashEqual>  => new_expression_assignment_expression_operator_slash_equal(<>),
    <operator: PercentEqual>  => new_expression_assignment_expression_operator_percent_equal(<>),
    <operator: AsteriskEqual>  => new_expression_assignment_expression_operator_asterisk_equal(<>),
    <operator: AmpersandEqual>  => new_expression_assignment_expression_operator_ampersand_equal(<>),
    <operator: LessThanLessThanEqual>  => new_expression_assignment_expression_operator_less_than_less_than_equal(<>),
    <operator: GreaterThanGreaterThanEqual>  => new_expression_assignment_expression_operator_greater_than_greater_than_equal(<>),
    <operator: GreaterThanGreaterThanGreaterThanEqual>  => new_expression_assignment_expression_operator_greater_than_greater_than_greater_than_equal(<>),
};

// A rule matching en empty `IdentifierPath`
NoIdentPath: parser_helpers::SeparatedIdentifierPath = {};

// An Index Access Path that is parametric over the IdentifierPath rule used for member access and index access
IndexAccessPath<IdentPathRule>: parser_helpers::IndexAccessPath = {
    // As before, we usually care about trailing constructs, so the brackets serve as markers to reset the parametric rule
    <iap: IndexAccessPath<SeparatedIdentifierPath>> <open_bracket: OpenBracket>  <start: (Expression)?>  <end: (IndexAccessEnd)?>  <close_bracket: CloseBracket>  => parser_helpers::index_access_path_add_index(<>),
    <IndexAccessPath1<IdentPathRule>>  => <>,
};
IndexAccessPath1<IdentPathRule>: parser_helpers::IndexAccessPath = {
    <separated_identifier_path: IdentPathRule> => parser_helpers::new_index_access_path_from_separated_identifier_path(<>),
    <elementary_type: ElementaryType>  => parser_helpers::new_index_access_path_from_elementary_type(<>),
};
                                        )
                                    )
                                ),
                                Struct(
                                    name = IndexAccessEnd,
                                    fields = (
                                        colon = Required(Colon),
                                        end = Optional(reference = Expression)
                                    )
                                )
                            ]
                        ),
                        Topic(
                            title = "Function Calls",
                            items = [
                                Enum(
                                    name = ArgumentsDeclaration,
                                    variants = [
                                        EnumVariant(reference = PositionalArgumentsDeclaration),
                                        EnumVariant(reference = NamedArgumentsDeclaration)
                                    ]
                                ),
                                Struct(
                                    name = PositionalArgumentsDeclaration,
                                    fields = (
                                        open_paren = Required(OpenParen),
                                        arguments = Required(PositionalArguments),
                                        close_paren = Required(CloseParen)
                                    )
                                ),
                                Separated(
                                    name = PositionalArguments,
                                    reference = Expression,
                                    separator = Comma,
                                    allow_empty = true
                                ),
                                Struct(
                                    name = NamedArgumentsDeclaration,
                                    fields = (
                                        open_paren = Required(OpenParen),
                                        arguments = Required(NamedArgumentGroup),
                                        close_paren = Required(CloseParen)
                                    )
                                ),
                                Struct(
                                    name = NamedArgumentGroup,
                                    fields = (
                                        open_brace = Required(OpenBrace),
                                        arguments = Required(NamedArguments),
                                        close_brace = Required(CloseBrace)
                                    )
                                ),
                                Separated(
                                    name = NamedArguments,
                                    reference = NamedArgument,
                                    separator = Comma,
                                    allow_empty = true
                                ),
                                Separated(
                                    name = CallOptions,
                                    reference = NamedArgument,
                                    separator = Comma,
                                    // These cannot be empty as they're ambiguous with `try <EXPR> {} catch {}`
                                    allow_empty = false
                                ),
                                Struct(
                                    name = NamedArgument,
                                    fields = (
                                        name = Required(Identifier),
                                        colon = Required(Colon),
                                        value = Required(Expression)
                                    )
                                )
                            ]
                        ),
                        Topic(
                            title = "Primary Expressions",
                            items = [
                                Struct(
                                    name = TypeExpression,
                                    fields = (
                                        type_keyword = Required(TypeKeyword),
                                        open_paren = Required(OpenParen),
                                        type_name = Required(TypeName),
                                        close_paren = Required(CloseParen)
                                    )
                                ),
                                Struct(
                                    name = NewExpression,
                                    fields = (
                                        new_keyword = Required(NewKeyword),
                                        type_name = Required(TypeName)
                                    ),
                                    parser_options = ParserOptions(
                                        inline = false,
                                        verbatim = Code(
// We avoid function types entirely in new expressions, this is ok since they're not allowed
// in Solidity, but the error will be syntactic rather than semantic, which may be confusing.
//
// We do this to avoid the amibiguity of `try new function () returns (uint) ...`, where the returns clause may be
// parsed either as part of the function type or as part of a try statement.
NewExpression: NewExpression = {
    <new_keyword: NewKeyword>  <type_name: TypeName1<NoFunctionType, IndexAccessPath<SeparatedIdentifierPath>>>  => new_new_expression(<>),

};

NoFunctionType: FunctionType = {};
                                        )
                                    )
                                ),
                                Struct(
                                    name = TupleExpression,
                                    fields = (
                                        open_paren = Required(OpenParen),
                                        items = Required(TupleValues),
                                        close_paren = Required(CloseParen)
                                    )
                                ),
                                Separated(
                                    name = TupleValues,
                                    reference = TupleValue,
                                    separator = Comma,
                                    parser_options = ParserOptions(
                                        inline = false,
                                        verbatim = Code(
// See the comment around TupleDeconstructionStatement for an explanation of this rule.
#[inline]
TupleValues: TupleValues = {
    <prefix: TuplePrefix> => {
        // No commas is the empty tuple `()`, with no elements at all. Otherwise we need to
        // add an extra empty element, since the trailing comma indicates an additional
        // empty tuple value.
        let count = if prefix == 0 { 0 } else { prefix + 1 };
        let elements = (0..count).map(|_| new_tuple_value(None)).collect();
        new_tuple_values(elements)
    },
    <prefix: TuplePrefix> <differentiator: Expression> <tuple_value: (Comma <Separated<Comma, <TupleValue>>>)?>  => {
        let mut elements: Vec<_> = (0..prefix).map(|_| new_tuple_value(None)).collect();
        elements.push(new_tuple_value(Some(differentiator)));
        elements.extend(tuple_value.unwrap_or(vec![]));
        new_tuple_values(elements)
    },

};
                                        )
                                    )
                                ),
                                Struct(
                                    name = TupleValue,
                                    fields = (expression = Optional(reference = Expression))
                                ),
                                Struct(
                                    name = ArrayExpression,
                                    fields = (
                                        open_bracket = Required(OpenBracket),
                                        items = Required(ArrayValues),
                                        close_bracket = Required(CloseBracket)
                                    )
                                ),
                                Separated(
                                    name = ArrayValues,
                                    reference = Expression,
                                    separator = Comma,
                                    allow_empty = true
                                )
                            ]
                        ),
                        Topic(
                            title = "Numbers",
                            items = [
                                Struct(
                                    name = HexNumberExpression,
                                    fields = (
                                        literal = Required(HexLiteral)
                                    )
                                ),
                                Struct(
                                    name = DecimalNumberExpression,
                                    fields = (
                                        literal = Required(DecimalLiteral),
                                        unit = Optional(reference = NumberUnit)
                                    )
                                ),
                                Token(
                                    name = HexLiteral,
                                    definitions = [TokenDefinition(
                                        scanner = Sequence([
                                            Atom("0x"),
                                            OneOrMore(Fragment(HexCharacter)),
                                            ZeroOrMore(Sequence([
                                                Atom("_"),
                                                OneOrMore(Fragment(HexCharacter))
                                            ]))
                                        ]),
                                        reject_suffix = Fragment(IdentifierScanner)
                                    )]
                                ),
                                Token(
                                    name = DecimalLiteral,
                                    definitions = [
                                        // An integer, without a fraction or an exponent:
                                        TokenDefinition(
                                            scanner = Fragment(DecimalInteger),
                                            reject_suffix = Choice([
                                                Fragment(IdentifierScanner),
                                                Atom("._"),
                                                // A digit matched after it means a leading zero, like in `01`, and octal numbers are not allowed:
                                                Range(inclusive_start = '0', inclusive_end = '9')
                                            ])
                                        ),
                                        // A number with a fraction, or an exponent, or both:
                                        TokenDefinition(
                                            scanner = Choice([
                                                Sequence([
                                                    Fragment(DecimalInteger),
                                                    Choice([
                                                        Sequence([
                                                            Atom("."),
                                                            Fragment(DecimalDigits),
                                                            Optional(Fragment(DecimalExponent))
                                                        ]),
                                                        Fragment(DecimalExponent)
                                                    ])
                                                ]),
                                                Sequence([
                                                    Atom("."),
                                                    Fragment(DecimalDigits),
                                                    Optional(Fragment(DecimalExponent))
                                                ])
                                            ]),
                                            reject_suffix = Choice([
                                                Fragment(IdentifierScanner),
                                                // A digit matched after it means a leading zero in the exponent, like in `1e010`:
                                                Range(inclusive_start = '0', inclusive_end = '9')
                                            ])
                                        )
                                    ]
                                ),
                                // Unlike the fraction, the integer part and the exponent cannot have leading zeros:
                                Fragment(
                                    name = DecimalInteger,
                                    scanner = Choice([
                                        Atom("0"),
                                        Sequence([
                                            Range(inclusive_start = '1', inclusive_end = '9'),
                                            ZeroOrMore(Range(
                                                inclusive_start = '0',
                                                inclusive_end = '9'
                                            )),
                                            ZeroOrMore(Sequence([
                                                Atom("_"),
                                                OneOrMore(Range(
                                                    inclusive_start = '0',
                                                    inclusive_end = '9'
                                                ))
                                            ]))
                                        ])
                                    ])
                                ),
                                Fragment(
                                    name = DecimalDigits,
                                    scanner = Sequence([
                                        OneOrMore(Range(
                                            inclusive_start = '0',
                                            inclusive_end = '9'
                                        )),
                                        ZeroOrMore(Sequence([
                                            Atom("_"),
                                            OneOrMore(Range(
                                                inclusive_start = '0',
                                                inclusive_end = '9'
                                            ))
                                        ]))
                                    ])
                                ),
                                Fragment(
                                    name = DecimalExponent,
                                    scanner = Sequence([
                                        Choice([Atom("e"), Atom("E")]),
                                        Optional(Atom("-")),
                                        // We don't allow a leading `0` on the exponent
                                        Fragment(DecimalInteger)
                                    ])
                                ),
                                Enum(
                                    name = NumberUnit,
                                    variants = [
                                        // 1e-18 ETH
                                        EnumVariant(reference = WeiKeyword),
                                        // 1e-9 ETH
                                        EnumVariant(reference = GweiKeyword),
                                        // 1 ETH
                                        EnumVariant(reference = EtherKeyword),
                                        EnumVariant(reference = SecondsKeyword),
                                        EnumVariant(reference = MinutesKeyword),
                                        EnumVariant(reference = HoursKeyword),
                                        EnumVariant(reference = DaysKeyword),
                                        EnumVariant(reference = WeeksKeyword)
                                    ]
                                )
                            ]
                        ),
                        Topic(
                            title = "Strings",
                            items = [
                                Enum(
                                    name = StringExpression,
                                    variants = [
                                        EnumVariant(reference = StringLiterals),
                                        EnumVariant(reference = HexStringLiterals),
                                        EnumVariant(reference = UnicodeStringLiterals)
                                    ]
                                ),
                                Repeated(
                                    name = StringLiterals,
                                    reference = StringLiteral
                                ),
                                Token(
                                    name = StringLiteral,
                                    definitions = [TokenDefinition(
                                        // This scanner is quite lenient, we lex and parse non-ASCII characters
                                        // and validate later, this lets parse older Solidity versions
                                        scanner = Choice([
                                            Sequence([
                                                Atom("'"),
                                                ZeroOrMore(Choice([
                                                    Fragment(EscapeSequence),
                                                    Not(['\'', '\\', '\r', '\n'])
                                                ])),
                                                Atom("'")
                                            ]),
                                            Sequence([
                                                Atom("\""),
                                                ZeroOrMore(Choice([
                                                    Fragment(EscapeSequence),
                                                    Not(['"', '\\', '\r', '\n'])
                                                ])),
                                                Atom("\"")
                                            ])
                                        ])
                                    )]
                                ),
                                Repeated(
                                    name = HexStringLiterals,
                                    reference = HexStringLiteral
                                ),
                                Token(
                                    name = HexStringLiteral,
                                    definitions = [TokenDefinition(
                                        scanner = Choice([
                                            Sequence([
                                                Atom("hex'"),
                                                Optional(Fragment(HexStringContents)),
                                                Atom("'")
                                            ]),
                                            Sequence([
                                                Atom("hex\""),
                                                Optional(Fragment(HexStringContents)),
                                                Atom("\"")
                                            ])
                                        ])
                                    )]
                                ),
                                Fragment(
                                    name = HexStringContents,
                                    scanner = Sequence([
                                        Fragment(HexCharacter),
                                        Fragment(HexCharacter),
                                        ZeroOrMore(Sequence([
                                            Optional(Atom("_")),
                                            Fragment(HexCharacter),
                                            Fragment(HexCharacter)
                                        ]))
                                    ])
                                ),
                                Repeated(
                                    name = UnicodeStringLiterals,
                                    reference = UnicodeStringLiteral
                                ),
                                Token(
                                    name = UnicodeStringLiteral,
                                    definitions = [TokenDefinition(
                                        scanner = Choice([
                                            Sequence([
                                                Atom("unicode'"),
                                                ZeroOrMore(Choice([
                                                    Fragment(EscapeSequence),
                                                    Not(['\'', '\\', '\r', '\n'])
                                                ])),
                                                Atom("'")
                                            ]),
                                            Sequence([
                                                Atom("unicode\""),
                                                ZeroOrMore(Choice([
                                                    Fragment(EscapeSequence),
                                                    Not(['"', '\\', '\r', '\n'])
                                                ])),
                                                Atom("\"")
                                            ])
                                        ])
                                    )]
                                ),
                                Fragment(
                                    name = EscapeSequence,
                                    // Matches any escaped character, counting the CRLF line break (`\r\n`)
                                    // as a single character
                                    scanner = Sequence([
                                        Atom("\\"),
                                        Choice([Atom("\r\n"), AnyChar])
                                    ])
                                ),
                                Fragment(
                                    name = HexCharacter,
                                    scanner = Choice([
                                        Range(inclusive_start = '0', inclusive_end = '9'),
                                        Range(inclusive_start = 'a', inclusive_end = 'f'),
                                        Range(inclusive_start = 'A', inclusive_end = 'F')
                                    ])
                                )
                            ]
                        ),
                        Topic(
                            title = "Identifiers",
                            items = [
                                // Since an identifier path can include the reserved keyword `address` as parth of the path
                                // we use `IdentifierPathElement` to represent each element, instead of `Identifier`.
                                Separated(
                                    name = IdentifierPath,
                                    reference = IdentifierPathElement,
                                    separator = Period,
                                    parser_options = ParserOptions(
                                        inline = false,
                                        verbatim = Code(
// We need to force this to differentiate the first element from not being
// an `AddressKeyword`
IdentifierPath: IdentifierPath = {
    <path: SeparatedIdentifierPath>  => parser_helpers::new_identifier_path_from_separated_identifier_path(path),

};
// A path can also be reinterpreted as a chain of member accesses, which needs the
// periods that an `IdentifierPath` doesn't keep, so we hold on to them until we
// know which of the two we're building.
SeparatedIdentifierPath: parser_helpers::SeparatedIdentifierPath = {
    <head: Identifier>  => parser_helpers::new_separated_identifier_path_from_identifier(<>),
    <head: Identifier>  <tail: Repeated<IdentifierPathTailElement>>  => parser_helpers::new_separated_identifier_path_from_identifier_and_tail(<>),

};
// Each element after the head, paired with the period that precedes it.
IdentifierPathTailElement: (Period, IdentifierPathElement) = {
    <period: Period>  <element: IdentifierPathElement>  => (period, element),

};
                                        )
                                    )
                                ),
                                Enum(
                                    // An element of an identifier path can be either an identifier or the reserved `address` keyword
                                    // Note: This is also used on `MemberAccessExpression`
                                    name = IdentifierPathElement,
                                    variants = [
                                        EnumVariant(reference = Identifier),
                                        EnumVariant(reference = AddressKeyword)
                                    ]
                                ),
                                Token(
                                    name = Identifier,
                                    definitions = [TokenDefinition(scanner = Fragment(IdentifierScanner))]
                                ),
                                Fragment(
                                    name = IdentifierScanner,
                                    scanner = Sequence([
                                        Fragment(IdentifierStart),
                                        ZeroOrMore(Fragment(IdentifierPart))
                                    ])
                                ),
                                Fragment(
                                    name = IdentifierStart,
                                    scanner = Choice([
                                        Atom("_"),
                                        Atom("$"),
                                        Range(inclusive_start = 'a', inclusive_end = 'z'),
                                        Range(inclusive_start = 'A', inclusive_end = 'Z')
                                    ])
                                ),
                                Fragment(
                                    name = IdentifierPart,
                                    scanner = Choice([
                                        Fragment(IdentifierStart),
                                        Range(inclusive_start = '0', inclusive_end = '9')
                                    ])
                                )
                            ]
                        )
                    ]
                )
            ]
        ),
        LexicalContext(
            name = Yul,
            identifier_token = YulIdentifier,
            sections = [Section(
                title = "Yul",
                topics = [
                    Topic(
                        title = "Yul Statements",
                        items = [
                            Struct(
                                name = YulFlagsDeclaration,
                                enabled = From("0.8.13"),
                                fields = (
                                    open_paren = Required(YulOpenParen),
                                    flags = Required(YulFlags),
                                    close_paren = Required(YulCloseParen)
                                )
                            ),
                            Separated(
                                name = YulFlags,
                                reference = YulStringLiteral,
                                separator = YulComma,
                                enabled = From("0.8.13")
                            ),
                            Struct(
                                name = YulBlock,
                                fields = (
                                    open_brace = Required(YulOpenBrace),
                                    statements = Required(YulStatements),
                                    close_brace = Required(YulCloseBrace)
                                )
                            ),
                            Repeated(
                                name = YulStatements,
                                reference = YulStatement,
                                allow_empty = true
                            ),
                            Enum(
                                name = YulStatement,
                                variants = [
                                    EnumVariant(reference = YulBlock),
                                    EnumVariant(reference = YulFunctionDefinition),
                                    EnumVariant(reference = YulIfStatement),
                                    EnumVariant(reference = YulForStatement),
                                    EnumVariant(reference = YulSwitchStatement),
                                    EnumVariant(reference = YulLeaveStatement),
                                    EnumVariant(reference = YulBreakStatement),
                                    EnumVariant(reference = YulContinueStatement),
                                    EnumVariant(reference = YulVariableAssignmentStatement),
                                    EnumVariant(reference = YulVariableDeclarationStatement),
                                    EnumVariant(reference = YulExpression)
                                ]
                            ),
                            Struct(
                                name = YulFunctionDefinition,
                                fields = (
                                    function_keyword = Required(YulFunctionKeyword),
                                    name = Required(YulIdentifier),
                                    parameters = Required(YulParametersDeclaration),
                                    returns = Optional(reference = YulReturnsDeclaration),
                                    body = Required(YulBlock)
                                )
                            ),
                            Struct(
                                name = YulParametersDeclaration,
                                fields = (
                                    open_paren = Required(YulOpenParen),
                                    parameters = Required(YulParameters),
                                    close_paren = Required(YulCloseParen)
                                )
                            ),
                            Separated(
                                name = YulParameters,
                                reference = YulIdentifier,
                                separator = YulComma,
                                allow_empty = true
                            ),
                            Struct(
                                name = YulReturnsDeclaration,
                                fields = (
                                    minus_greater_than = Required(YulMinusGreaterThan),
                                    variables = Required(YulVariableNames)
                                )
                            ),
                            Separated(
                                name = YulVariableNames,
                                reference = YulIdentifier,
                                separator = YulComma
                            ),
                            Struct(
                                name = YulVariableDeclarationStatement,
                                fields = (
                                    let_keyword = Required(YulLetKeyword),
                                    variables = Required(YulVariableNames),
                                    value = Optional(reference = YulVariableDeclarationValue)
                                )
                            ),
                            Struct(
                                name = YulVariableDeclarationValue,
                                fields = (
                                    assignment = Required(YulColonEqual),
                                    expression = Required(YulExpression)
                                )
                            ),
                            Struct(
                                name = YulVariableAssignmentStatement,
                                fields = (
                                    variables = Required(YulPaths),
                                    assignment = Required(YulColonEqual),
                                    expression = Required(YulExpression)
                                )
                            ),
                            Struct(
                                name = YulIfStatement,
                                fields = (
                                    if_keyword = Required(YulIfKeyword),
                                    condition = Required(YulExpression),
                                    body = Required(YulBlock)
                                )
                            ),
                            Struct(
                                name = YulForStatement,
                                fields = (
                                    for_keyword = Required(YulForKeyword),
                                    initialization = Required(YulBlock),
                                    condition = Required(YulExpression),
                                    iterator = Required(YulBlock),
                                    body = Required(YulBlock)
                                )
                            ),
                            Struct(
                                name = YulSwitchStatement,
                                fields = (
                                    switch_keyword = Required(YulSwitchKeyword),
                                    expression = Required(YulExpression),
                                    cases = Required(YulSwitchCases)
                                )
                            ),
                            Repeated(name = YulSwitchCases, reference = YulSwitchCase),
                            Enum(
                                name = YulSwitchCase,
                                variants = [
                                    EnumVariant(reference = YulDefaultCase),
                                    EnumVariant(reference = YulValueCase)
                                ]
                            ),
                            Struct(
                                name = YulDefaultCase,
                                fields = (
                                    default_keyword = Required(YulDefaultKeyword),
                                    body = Required(YulBlock)
                                )
                            ),
                            Struct(
                                name = YulValueCase,
                                fields = (
                                    case_keyword = Required(YulCaseKeyword),
                                    value = Required(YulLiteral),
                                    body = Required(YulBlock)
                                )
                            ),
                            Struct(
                                name = YulLeaveStatement,
                                fields = (leave_keyword = Required(YulLeaveKeyword))
                            ),
                            Struct(
                                name = YulBreakStatement,
                                fields = (break_keyword = Required(YulBreakKeyword))
                            ),
                            Struct(
                                name = YulContinueStatement,
                                fields = (continue_keyword = Required(YulContinueKeyword))
                            )
                        ]
                    ),
                    Topic(
                        title = "Yul Expressions",
                        items = [
                            Precedence(
                                name = YulExpression,
                                precedence_expressions = [PrecedenceExpression(
                                    name = YulFunctionCallExpression,
                                    operators = [PrecedenceOperator(
                                        model = Postfix,
                                        fields = (
                                            open_paren = Required(YulOpenParen),
                                            arguments = Required(YulArguments),
                                            close_paren = Required(YulCloseParen)
                                        )
                                    )]
                                )],
                                primary_expressions = [
                                    PrimaryExpression(reference = YulLiteral),
                                    PrimaryExpression(reference = YulPath)
                                ]
                            ),
                            Separated(
                                name = YulArguments,
                                reference = YulExpression,
                                separator = YulComma,
                                allow_empty = true
                            ),
                            Separated(name = YulPaths, reference = YulPath, separator = YulComma),
                            Separated(
                                name = YulPath,
                                reference = YulIdentifier,
                                separator = YulPeriod
                            ),
                            Token(
                                name = YulIdentifier,
                                definitions = [TokenDefinition(scanner = Fragment(YulIdentifierScanner))]
                            ),
                            Fragment(
                                name = YulIdentifierScanner,
                                scanner = Sequence([
                                    Fragment(YulIdentifierStart),
                                    ZeroOrMore(Fragment(YulIdentifierPart))
                                ])
                            ),
                            Fragment(
                                name = YulIdentifierStart,
                                scanner = Choice([
                                    Atom("_"),
                                    Atom("$"),
                                    Range(inclusive_start = 'a', inclusive_end = 'z'),
                                    Range(inclusive_start = 'A', inclusive_end = 'Z')
                                ])
                            ),
                            Fragment(
                                name = YulIdentifierPart,
                                scanner = Choice([
                                    Fragment(YulIdentifierStart),
                                    Range(inclusive_start = '0', inclusive_end = '9')
                                ])
                            ),
                            Enum(
                                name = YulLiteral,
                                variants = [
                                    EnumVariant(reference = YulTrueKeyword),
                                    EnumVariant(reference = YulFalseKeyword),
                                    EnumVariant(reference = YulDecimalLiteral),
                                    EnumVariant(reference = YulHexLiteral),
                                    EnumVariant(reference = YulHexStringLiteral),
                                    EnumVariant(reference = YulStringLiteral)
                                ]
                            ),
                            Token(
                                name = YulDecimalLiteral,
                                definitions = [TokenDefinition(
                                    scanner = Choice([
                                        Atom("0"),
                                        Sequence([
                                            Range(inclusive_start = '1', inclusive_end = '9'),
                                            ZeroOrMore(Range(
                                                inclusive_start = '0',
                                                inclusive_end = '9'
                                            ))
                                        ])
                                    ]),
                                    reject_suffix = Choice([
                                        Fragment(YulIdentifierScanner),
                                        // A digit matched after it means a leading zero, like in `01`, and octal numbers are not allowed:
                                        Range(inclusive_start = '0', inclusive_end = '9')
                                    ])
                                )]
                            ),
                            Token(
                                name = YulHexLiteral,
                                definitions = [TokenDefinition(
                                    scanner = Sequence([
                                        Atom("0x"),
                                        OneOrMore(Fragment(YulHexCharacter))
                                    ]),
                                    reject_suffix = Fragment(YulIdentifierScanner)
                                )]
                            ),
                            Token(
                                name = YulHexStringLiteral,
                                definitions = [TokenDefinition(
                                    scanner = Choice([
                                        Sequence([
                                            Atom("hex'"),
                                            Optional(Fragment(YulHexStringContents)),
                                            Atom("'")
                                        ]),
                                        Sequence([
                                            Atom("hex\""),
                                            Optional(Fragment(YulHexStringContents)),
                                            Atom("\"")
                                        ])
                                    ])
                                )]
                            ),
                            Fragment(
                                name = YulHexStringContents,
                                scanner = Sequence([
                                    Fragment(YulHexCharacter),
                                    Fragment(YulHexCharacter),
                                    ZeroOrMore(Sequence([
                                        Optional(Atom("_")),
                                        Fragment(YulHexCharacter),
                                        Fragment(YulHexCharacter)
                                    ]))
                                ])
                            ),
                            Token(
                                name = YulStringLiteral,
                                definitions = [TokenDefinition(
                                    // This scanner is quite lenient, we lex and parse non-ASCII characters
                                    // and validate later, this lets parse older Solidity versions
                                    scanner = Choice([
                                        Sequence([
                                            Atom("'"),
                                            ZeroOrMore(Choice([
                                                Fragment(YulEscapeSequence),
                                                Not(['\'', '\\', '\r', '\n'])
                                            ])),
                                            Atom("'")
                                        ]),
                                        Sequence([
                                            Atom("\""),
                                            ZeroOrMore(Choice([
                                                Fragment(YulEscapeSequence),
                                                Not(['"', '\\', '\r', '\n'])
                                            ])),
                                            Atom("\"")
                                        ])
                                    ])
                                )]
                            ),
                            Fragment(
                                name = YulEscapeSequence,
                                // Matches any escaped character, counting the CRLF line break (`\r\n`)
                                // as a single character
                                scanner = Sequence([
                                    Atom("\\"),
                                    Choice([Atom("\r\n"), AnyChar])
                                ])
                            ),
                            Fragment(
                                name = YulHexCharacter,
                                scanner = Choice([
                                    Range(inclusive_start = '0', inclusive_end = '9'),
                                    Range(inclusive_start = 'a', inclusive_end = 'f'),
                                    Range(inclusive_start = 'A', inclusive_end = 'F')
                                ])
                            )
                        ]
                    ),
                    Topic(
                        title = "Yul Keywords",
                        items = [
                            Keyword(name = YulBreakKeyword, scanner = Atom("break")),
                            Keyword(name = YulCaseKeyword, scanner = Atom("case")),
                            Keyword(name = YulContinueKeyword, scanner = Atom("continue")),
                            Keyword(name = YulDefaultKeyword, scanner = Atom("default")),
                            Keyword(name = YulFalseKeyword, scanner = Atom("false")),
                            Keyword(name = YulForKeyword, scanner = Atom("for")),
                            Keyword(name = YulFunctionKeyword, scanner = Atom("function")),
                            Keyword(
                                name = YulHexKeyword,
                                enabled = Never,
                                scanner = Atom("hex")
                            ),
                            Keyword(name = YulIfKeyword, scanner = Atom("if")),
                            Keyword(name = YulLeaveKeyword, scanner = Atom("leave")),
                            Keyword(name = YulLetKeyword, scanner = Atom("let")),
                            Keyword(
                                name = YulSuperKeyword,
                                enabled = Never,
                                scanner = Atom("super")
                            ),
                            Keyword(name = YulSwitchKeyword, scanner = Atom("switch")),
                            Keyword(
                                name = YulThisKeyword,
                                enabled = Never,
                                scanner = Atom("this")
                            ),
                            Keyword(name = YulTrueKeyword, scanner = Atom("true"))
                        ]
                    ),
                    Topic(
                        title = "Yul Punctuation",
                        items = [
                            Token(
                                name = YulCloseBrace,
                                definitions = [TokenDefinition(scanner = Atom("}"))]
                            ),
                            Token(
                                name = YulCloseParen,
                                definitions = [TokenDefinition(scanner = Atom(")"))]
                            ),
                            Token(
                                name = YulColonEqual,
                                definitions = [TokenDefinition(scanner = Atom(":="))]
                            ),
                            Token(
                                name = YulComma,
                                definitions = [TokenDefinition(scanner = Atom(","))]
                            ),
                            Token(
                                name = YulMinusGreaterThan,
                                definitions = [TokenDefinition(scanner = Atom("->"))]
                            ),
                            Token(
                                name = YulOpenBrace,
                                definitions = [TokenDefinition(scanner = Atom("{"))]
                            ),
                            Token(
                                name = YulOpenParen,
                                definitions = [TokenDefinition(scanner = Atom("("))]
                            ),
                            Token(
                                name = YulPeriod,
                                definitions = [TokenDefinition(scanner = Atom("."))]
                            )
                        ]
                    ),
                    Topic(
                        title = "Trivia",
                        items = [
                            Trivia(
                                name = YulWhitespace,
                                scanner = OneOrMore(Choice([Atom(" "), Atom("\t")]))
                            ),
                            Trivia(
                                name = YulEndOfLine,
                                scanner = Choice([
                                    Atom("\n"),
                                    Sequence([Atom("\r"), Optional(Atom("\n"))])
                                ])
                            ),
                            Trivia(
                                name = YulSingleLineComment,
                                category = RegularComment,
                                scanner = Sequence([Atom("//"), ZeroOrMore(Not(['\r', '\n']))])
                            ),
                            Trivia(
                                name = YulMultiLineComment,
                                category = RegularComment,
                                // https://stackoverflow.com/a/36328890
                                scanner = Sequence([
                                    Atom("/*"),
                                    ZeroOrMore(Not(['*'])),
                                    OneOrMore(Atom("*")),
                                    ZeroOrMore(Sequence([
                                        Not(['/', '*']),
                                        ZeroOrMore(Not(['*'])),
                                        OneOrMore(Atom("*"))
                                    ])),
                                    Atom("/")
                                ])
                            ),
                            Trivia(
                                name = YulSingleLineNatSpecComment,
                                category = NatSpecComment,
                                // `////` is a regular comment
                                scanner = Sequence([
                                    Atom("///"),
                                    Optional(Sequence([Not(['/', '\r', '\n']), ZeroOrMore(Not(['\r', '\n']))]))
                                ])
                            ),
                            Trivia(
                                name = YulMultiLineNatSpecComment,
                                category = NatSpecComment,
                                // https://stackoverflow.com/a/36328890
                                scanner = Sequence([
                                    Atom("/**"),
                                    // `/**/` and `/***` are regular comments
                                    Not(['/', '*']),
                                    ZeroOrMore(Not(['*'])),
                                    OneOrMore(Atom("*")),
                                    ZeroOrMore(Sequence([
                                        Not(['/', '*']),
                                        ZeroOrMore(Not(['*'])),
                                        OneOrMore(Atom("*"))
                                    ])),
                                    Atom("/")
                                ])
                            )
                        ]
                    )
                ]
            )]
        )
    ],
    built_ins = [
        BuiltInContext(
            name = Solidity,
            scopes = [
                BuiltInScope(
                    name = Global,
                    definitions = [
                        BuiltInSymbol(name = Abi, symbol = "abi"),
                        BuiltInFunction(
                            name = Addmod,
                            symbol = "addmod",
                            arity = Fixed(parameters = 3, returns = 1)
                        ),
                        BuiltInFunction(
                            name = Assert,
                            symbol = "assert",
                            arity = Fixed(parameters = 1, returns = 0)
                        ),
                        BuiltInFunction(
                            name = Blobhash,
                            symbol = "blobhash",
                            enabled = From("0.8.24"),
                            evm_enabled = From(Cancun),
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInSymbol(name = Block, symbol = "block"),
                        BuiltInFunction(
                            name = Blockhash,
                            symbol = "blockhash",
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = Ecrecover,
                            symbol = "ecrecover",
                            arity = Fixed(parameters = 4, returns = 1)
                        ),
                        BuiltInFunction(
                            name = Erc7201,
                            symbol = "erc7201",
                            enabled = From("0.8.35"),
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = Gasleft,
                            symbol = "gasleft",
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = Keccak256,
                            symbol = "keccak256",
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInSymbol(name = Msg, symbol = "msg"),
                        BuiltInFunction(
                            name = Mulmod,
                            symbol = "mulmod",
                            arity = Fixed(parameters = 3, returns = 1)
                        ),
                        BuiltInSymbol(name = Now, symbol = "now", enabled = Never),
                        BuiltInFunction(name = Require, symbol = "require", arity = Overloaded),
                        BuiltInFunction(name = Revert, symbol = "revert", arity = Overloaded),
                        BuiltInFunction(
                            name = Ripemd160,
                            symbol = "ripemd160",
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = Selfdestruct,
                            symbol = "selfdestruct",
                            arity = Fixed(parameters = 1, returns = 0)
                        ),
                        BuiltInFunction(
                            name = Sha256,
                            symbol = "sha256",
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = Sha3,
                            symbol = "sha3",
                            enabled = Never,
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = Suicide,
                            symbol = "suicide",
                            enabled = Never,
                            arity = Fixed(parameters = 1, returns = 0)
                        ),
                        BuiltInSymbol(name = Tx, symbol = "tx"),
                        // In Solidity, 'type(...)' parses as a 'TypeExpression', so it never refers to the global 'type'.
                        // But a Yul declaration can still shadow a Solidity global with the same name.
                        BuiltInSymbol(name = TypeGlobal, symbol = "type", enabled = Never)
                    ]
                ),
                BuiltInScope(
                    name = Abi,
                    definitions = [
                        // Takes two arguments, the second of which lists the types
                        // of the values to return.
                        BuiltInFunction(name = AbiDecode, symbol = "decode", arity = Variadic),
                        BuiltInFunction(name = AbiEncode, symbol = "encode", arity = Variadic),
                        BuiltInFunction(
                            name = AbiEncodeCall,
                            symbol = "encodeCall",
                            enabled = From("0.8.11"),
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = AbiEncodePacked,
                            symbol = "encodePacked",
                            arity = Variadic
                        ),
                        BuiltInFunction(
                            name = AbiEncodeWithSelector,
                            symbol = "encodeWithSelector",
                            arity = Variadic
                        ),
                        BuiltInFunction(
                            name = AbiEncodeWithSignature,
                            symbol = "encodeWithSignature",
                            arity = Variadic
                        )
                    ]
                ),
                BuiltInScope(
                    name = Block,
                    definitions = [
                        BuiltInSymbol(
                            name = BlockBasefee,
                            symbol = "basefee",
                            enabled = From("0.8.7"),
                            evm_enabled = From(London)
                        ),
                        BuiltInSymbol(
                            name = BlockBlobbasefee,
                            symbol = "blobbasefee",
                            enabled = From("0.8.24"),
                            evm_enabled = From(Cancun)
                        ),
                        BuiltInSymbol(
                            name = BlockChainid,
                            symbol = "chainid",
                            evm_enabled = From(Istanbul)
                        ),
                        BuiltInSymbol(name = BlockCoinbase, symbol = "coinbase"),
                        BuiltInSymbol(name = BlockDifficulty, symbol = "difficulty"),
                        BuiltInSymbol(name = BlockGaslimit, symbol = "gaslimit"),
                        BuiltInSymbol(name = BlockNumber, symbol = "number"),
                        BuiltInSymbol(
                            name = BlockPrevrandao,
                            symbol = "prevrandao",
                            enabled = From("0.8.18")
                        ),
                        BuiltInSymbol(
                            name = BlockSlotnum,
                            symbol = "slotnum",
                            enabled = From("0.8.37"),
                            evm_enabled = From(Amsterdam)
                        ),
                        BuiltInSymbol(name = BlockTimestamp, symbol = "timestamp")
                    ]
                ),
                BuiltInScope(
                    name = Msg,
                    definitions = [
                        BuiltInSymbol(name = MsgData, symbol = "data"),
                        BuiltInSymbol(name = MsgSender, symbol = "sender"),
                        BuiltInSymbol(name = MsgSig, symbol = "sig"),
                        BuiltInSymbol(name = MsgValue, symbol = "value")
                    ]
                ),
                BuiltInScope(
                    name = Tx,
                    definitions = [
                        BuiltInSymbol(name = TxGasPrice, symbol = "gasprice"),
                        BuiltInSymbol(name = TxOrigin, symbol = "origin")
                    ]
                ),
                BuiltInScope(
                    name = Address,
                    definitions = [
                        BuiltInSymbol(name = AddressBalance, symbol = "balance"),
                        BuiltInFunction(
                            name = AddressCall,
                            symbol = "call",
                            arity = Fixed(parameters = 1, returns = 2)
                        ),
                        BuiltInSymbol(name = AddressCode, symbol = "code"),
                        BuiltInSymbol(
                            name = AddressCodehash,
                            symbol = "codehash",
                            evm_enabled = From(Constantinople)
                        ),
                        BuiltInFunction(
                            name = AddressDelegatecall,
                            symbol = "delegatecall",
                            evm_enabled = From(Homestead),
                            arity = Fixed(parameters = 1, returns = 2)
                        ),
                        BuiltInFunction(
                            name = AddressSend,
                            symbol = "send",
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = AddressStaticcall,
                            symbol = "staticcall",
                            evm_enabled = From(Byzantium),
                            arity = Fixed(parameters = 1, returns = 2)
                        ),
                        BuiltInFunction(
                            name = AddressTransfer,
                            symbol = "transfer",
                            arity = Fixed(parameters = 1, returns = 0)
                        )
                    ]
                ),
                BuiltInScope(
                    name = Array,
                    definitions = [
                        BuiltInFunction(
                            name = ArrayPop,
                            symbol = "pop",
                            arity = Fixed(parameters = 0, returns = 0)
                        ),
                        BuiltInFunction(
                            name = ArrayPush,
                            symbol = "push",
                            internal_parameter = Code(TypeId),
                            arity = Overloaded
                        ),
                        BuiltInSymbol(name = Length, symbol = "length")
                    ]
                ),
                BuiltInScope(
                    name = ByteArray,
                    definitions = [BuiltInSymbol(name = ByteArrayLength, symbol = "length")]
                ),
                BuiltInScope(
                    name = BytesType,
                    definitions = [
                        BuiltInFunction(name = BytesConcat, symbol = "concat", arity = Variadic)
                    ]
                ),
                BuiltInScope(
                    name = StringType,
                    definitions = [
                        BuiltInFunction(name = StringConcat, symbol = "concat", arity = Variadic)
                    ]
                ),
                BuiltInScope(
                    name = Function,
                    definitions = [
                        BuiltInSymbol(name = FunctionAddress, symbol = "address"),
                        BuiltInSymbol(name = FunctionSelector, symbol = "selector")
                    ]
                ),
                BuiltInScope(
                    name = Error,
                    definitions = [
                        BuiltInSymbol(
                            name = ErrorSelector,
                            symbol = "selector",
                            enabled = From("0.8.4")
                        )
                    ]
                ),
                BuiltInScope(
                    name = Event,
                    definitions = [
                        BuiltInSymbol(
                            name = EventSelector,
                            symbol = "selector",
                            enabled = From("0.8.15")
                        )
                    ]
                ),
                BuiltInScope(
                    name = UserDefinedValueType,
                    definitions = [
                        BuiltInFunction(
                            name = Unwrap,
                            symbol = "unwrap",
                            enabled = From("0.8.8"),
                            internal_parameter = Code(NodeId),
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = Wrap,
                            symbol = "wrap",
                            enabled = From("0.8.8"),
                            internal_parameter = Code(NodeId),
                            arity = Fixed(parameters = 1, returns = 1)
                        )
                    ]
                ),
                BuiltInScope(
                    name = TypeContract,
                    definitions = [
                        BuiltInSymbol(name = TypeName, symbol = "name"),
                        BuiltInSymbol(name = TypeCreationCode, symbol = "creationCode"),
                        BuiltInSymbol(name = TypeRuntimeCode, symbol = "runtimeCode"),
                        BuiltInSymbol(name = TypeInterfaceId, symbol = "interfaceId")
                    ]
                ),
                BuiltInScope(
                    name = TypeEnum,
                    definitions = [
                        BuiltInSymbol(
                            name = TypeEnumMin,
                            symbol = "min",
                            enabled = From("0.8.8"),
                            internal_parameter = Code(TypeId)
                        ),
                        BuiltInSymbol(
                            name = TypeEnumMax,
                            symbol = "max",
                            enabled = From("0.8.8"),
                            internal_parameter = Code(TypeId)
                        )
                    ]
                ),
                BuiltInScope(
                    name = TypeInteger,
                    definitions = [
                        BuiltInSymbol(
                            name = TypeMin,
                            symbol = "min",
                            internal_parameter = Code(TypeId)
                        ),
                        BuiltInSymbol(
                            name = TypeMax,
                            symbol = "max",
                            internal_parameter = Code(TypeId)
                        )
                    ]
                ),
                BuiltInScope(
                    name = CallOption,
                    definitions = [
                        BuiltInSymbol(name = CallOptionGas, symbol = "gas"),
                        BuiltInSymbol(name = CallOptionSalt, symbol = "salt"),
                        BuiltInSymbol(name = CallOptionValue, symbol = "value")
                    ]
                ),
                // Recognised by the syntax around them, not looked up by symbol.
                BuiltInScope(
                    name = Contextual,
                    definitions = [
                        BuiltInSymbol(name = ModifierUnderscore, symbol = "_"),
                        BuiltInSymbol(
                            name = Type,
                            symbol = "type",
                            internal_parameter = Code(TypeId)
                        )
                    ]
                )
            ]
        ),
        BuiltInContext(
            name = Yul,
            scopes = [
                BuiltInScope(
                    name = Global,
                    definitions = [
                        BuiltInFunction(
                            name = YulAdd,
                            symbol = "add",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulAddmod,
                            symbol = "addmod",
                            arity = Fixed(parameters = 3, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulAddress,
                            symbol = "address",
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulAnd,
                            symbol = "and",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulBalance,
                            symbol = "balance",
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulBasefee,
                            symbol = "basefee",
                            enabled = From("0.8.7"),
                            evm_enabled = From(London),
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulBlobbasefee,
                            symbol = "blobbasefee",
                            enabled = From("0.8.24"),
                            evm_enabled = From(Cancun),
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulBlobhash,
                            symbol = "blobhash",
                            enabled = From("0.8.24"),
                            evm_enabled = From(Cancun),
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulBlockhash,
                            symbol = "blockhash",
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulByte,
                            symbol = "byte",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulCall,
                            symbol = "call",
                            arity = Fixed(parameters = 7, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulCallcode,
                            symbol = "callcode",
                            arity = Fixed(parameters = 7, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulCalldatacopy,
                            symbol = "calldatacopy",
                            arity = Fixed(parameters = 3, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulCalldataload,
                            symbol = "calldataload",
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulCalldatasize,
                            symbol = "calldatasize",
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulCaller,
                            symbol = "caller",
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulCallvalue,
                            symbol = "callvalue",
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulChainid,
                            symbol = "chainid",
                            evm_enabled = From(Istanbul),
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulClz,
                            symbol = "clz",
                            enabled = From("0.8.31"),
                            evm_enabled = From(Osaka),
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulCodecopy,
                            symbol = "codecopy",
                            arity = Fixed(parameters = 3, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulCodesize,
                            symbol = "codesize",
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulCoinbase,
                            symbol = "coinbase",
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulCreate,
                            symbol = "create",
                            arity = Fixed(parameters = 3, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulCreate2,
                            symbol = "create2",
                            evm_enabled = From(Constantinople),
                            arity = Fixed(parameters = 4, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulDelegatecall,
                            symbol = "delegatecall",
                            arity = Fixed(parameters = 6, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulDifficulty,
                            symbol = "difficulty",
                            evm_enabled = Till(Paris),
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulDiv,
                            symbol = "div",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulEq,
                            symbol = "eq",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulExp,
                            symbol = "exp",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulExtcodecopy,
                            symbol = "extcodecopy",
                            arity = Fixed(parameters = 4, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulExtcodehash,
                            symbol = "extcodehash",
                            evm_enabled = From(Constantinople),
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulExtcodesize,
                            symbol = "extcodesize",
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulGas,
                            symbol = "gas",
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulGaslimit,
                            symbol = "gaslimit",
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulGasprice,
                            symbol = "gasprice",
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulGt,
                            symbol = "gt",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulInvalid,
                            symbol = "invalid",
                            arity = Fixed(parameters = 0, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulIszero,
                            symbol = "iszero",
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulKeccak256,
                            symbol = "keccak256",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulLog0,
                            symbol = "log0",
                            arity = Fixed(parameters = 2, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulLog1,
                            symbol = "log1",
                            arity = Fixed(parameters = 3, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulLog2,
                            symbol = "log2",
                            arity = Fixed(parameters = 4, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulLog3,
                            symbol = "log3",
                            arity = Fixed(parameters = 5, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulLog4,
                            symbol = "log4",
                            arity = Fixed(parameters = 6, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulLt,
                            symbol = "lt",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulMcopy,
                            symbol = "mcopy",
                            enabled = From("0.8.24"),
                            evm_enabled = From(Cancun),
                            arity = Fixed(parameters = 3, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulMload,
                            symbol = "mload",
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulMod,
                            symbol = "mod",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulMsize,
                            symbol = "msize",
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulMstore,
                            symbol = "mstore",
                            arity = Fixed(parameters = 2, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulMstore8,
                            symbol = "mstore8",
                            arity = Fixed(parameters = 2, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulMul,
                            symbol = "mul",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulMulmod,
                            symbol = "mulmod",
                            arity = Fixed(parameters = 3, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulNot,
                            symbol = "not",
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulNumber,
                            symbol = "number",
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulOr,
                            symbol = "or",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulOrigin,
                            symbol = "origin",
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulPop,
                            symbol = "pop",
                            arity = Fixed(parameters = 1, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulPrevrandao,
                            symbol = "prevrandao",
                            enabled = From("0.8.18"),
                            evm_enabled = From(Paris),
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulReturn,
                            symbol = "return",
                            arity = Fixed(parameters = 2, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulReturndatacopy,
                            symbol = "returndatacopy",
                            evm_enabled = From(Byzantium),
                            arity = Fixed(parameters = 3, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulReturndatasize,
                            symbol = "returndatasize",
                            evm_enabled = From(Byzantium),
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulRevert,
                            symbol = "revert",
                            arity = Fixed(parameters = 2, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulSar,
                            symbol = "sar",
                            evm_enabled = From(Constantinople),
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulSdiv,
                            symbol = "sdiv",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulSelfbalance,
                            symbol = "selfbalance",
                            evm_enabled = From(Istanbul),
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulSelfdestruct,
                            symbol = "selfdestruct",
                            arity = Fixed(parameters = 1, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulSgt,
                            symbol = "sgt",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulShl,
                            symbol = "shl",
                            evm_enabled = From(Constantinople),
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulShr,
                            symbol = "shr",
                            evm_enabled = From(Constantinople),
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulSignextend,
                            symbol = "signextend",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulSload,
                            symbol = "sload",
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulSlt,
                            symbol = "slt",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulSlotnum,
                            symbol = "slotnum",
                            enabled = From("0.8.37"),
                            evm_enabled = From(Amsterdam),
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulSmod,
                            symbol = "smod",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulSstore,
                            symbol = "sstore",
                            arity = Fixed(parameters = 2, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulStaticcall,
                            symbol = "staticcall",
                            evm_enabled = From(Byzantium),
                            arity = Fixed(parameters = 6, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulStop,
                            symbol = "stop",
                            arity = Fixed(parameters = 0, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulSub,
                            symbol = "sub",
                            arity = Fixed(parameters = 2, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulTimestamp,
                            symbol = "timestamp",
                            arity = Fixed(parameters = 0, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulTload,
                            symbol = "tload",
                            enabled = From("0.8.24"),
                            evm_enabled = From(Cancun),
                            arity = Fixed(parameters = 1, returns = 1)
                        ),
                        BuiltInFunction(
                            name = YulTstore,
                            symbol = "tstore",
                            enabled = From("0.8.24"),
                            evm_enabled = From(Cancun),
                            arity = Fixed(parameters = 2, returns = 0)
                        ),
                        BuiltInFunction(
                            name = YulXor,
                            symbol = "xor",
                            arity = Fixed(parameters = 2, returns = 1)
                        )
                    ]
                ),
                BuiltInScope(
                    name = Suffix,
                    definitions = [
                        BuiltInSymbol(
                            name = YulAddressField,
                            symbol = "address",
                            enabled = From("0.8.10")
                        ),
                        BuiltInSymbol(name = YulLengthField, symbol = "length"),
                        BuiltInSymbol(name = YulOffset, symbol = "offset"),
                        BuiltInSymbol(
                            name = YulSelector,
                            symbol = "selector",
                            enabled = From("0.8.10")
                        ),
                        BuiltInSymbol(name = YulSlot, symbol = "slot")
                    ]
                )
            ],
            reserved_names = [
                ReservedName(symbol = "pc"),
                ReservedName(symbol = "jump"),
                ReservedName(symbol = "jumpi"),
                ReservedName(symbol = "jumpdest"),
                ReservedName(symbol = "chainid"),
                ReservedName(symbol = "create2"),
                ReservedName(symbol = "extcodehash"),
                ReservedName(symbol = "returndatacopy"),
                ReservedName(symbol = "returndatasize"),
                ReservedName(symbol = "sar"),
                ReservedName(symbol = "selfbalance"),
                ReservedName(symbol = "shl"),
                ReservedName(symbol = "shr"),
                ReservedName(symbol = "staticcall"),
                ReservedName(symbol = "difficulty"),
                ReservedName(symbol = "datasize"),
                ReservedName(symbol = "dataoffset"),
                ReservedName(symbol = "datacopy"),
                ReservedName(symbol = "linkersymbol"),
                ReservedName(symbol = "setimmutable"),
                ReservedName(symbol = "loadimmutable"),
                ReservedName(symbol = "push0", enabled = From("0.8.20")),
                ReservedName(symbol = "push1"),
                ReservedName(symbol = "push2"),
                ReservedName(symbol = "push3"),
                ReservedName(symbol = "push4"),
                ReservedName(symbol = "push5"),
                ReservedName(symbol = "push6"),
                ReservedName(symbol = "push7"),
                ReservedName(symbol = "push8"),
                ReservedName(symbol = "push9"),
                ReservedName(symbol = "push10"),
                ReservedName(symbol = "push11"),
                ReservedName(symbol = "push12"),
                ReservedName(symbol = "push13"),
                ReservedName(symbol = "push14"),
                ReservedName(symbol = "push15"),
                ReservedName(symbol = "push16"),
                ReservedName(symbol = "push17"),
                ReservedName(symbol = "push18"),
                ReservedName(symbol = "push19"),
                ReservedName(symbol = "push20"),
                ReservedName(symbol = "push21"),
                ReservedName(symbol = "push22"),
                ReservedName(symbol = "push23"),
                ReservedName(symbol = "push24"),
                ReservedName(symbol = "push25"),
                ReservedName(symbol = "push26"),
                ReservedName(symbol = "push27"),
                ReservedName(symbol = "push28"),
                ReservedName(symbol = "push29"),
                ReservedName(symbol = "push30"),
                ReservedName(symbol = "push31"),
                ReservedName(symbol = "push32"),
                ReservedName(symbol = "dup1"),
                ReservedName(symbol = "dup2"),
                ReservedName(symbol = "dup3"),
                ReservedName(symbol = "dup4"),
                ReservedName(symbol = "dup5"),
                ReservedName(symbol = "dup6"),
                ReservedName(symbol = "dup7"),
                ReservedName(symbol = "dup8"),
                ReservedName(symbol = "dup9"),
                ReservedName(symbol = "dup10"),
                ReservedName(symbol = "dup11"),
                ReservedName(symbol = "dup12"),
                ReservedName(symbol = "dup13"),
                ReservedName(symbol = "dup14"),
                ReservedName(symbol = "dup15"),
                ReservedName(symbol = "dup16"),
                ReservedName(symbol = "swap1"),
                ReservedName(symbol = "swap2"),
                ReservedName(symbol = "swap3"),
                ReservedName(symbol = "swap4"),
                ReservedName(symbol = "swap5"),
                ReservedName(symbol = "swap6"),
                ReservedName(symbol = "swap7"),
                ReservedName(symbol = "swap8"),
                ReservedName(symbol = "swap9"),
                ReservedName(symbol = "swap10"),
                ReservedName(symbol = "swap11"),
                ReservedName(symbol = "swap12"),
                ReservedName(symbol = "swap13"),
                ReservedName(symbol = "swap14"),
                ReservedName(symbol = "swap15"),
                ReservedName(symbol = "swap16")
            ]
        )
    ]
));
