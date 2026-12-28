ALIS/
│
├── Cargo.toml
├── README.md
├── LICENSE
│
├── crates/
│   │
│   ├── alien-cli/
│   │   └── src/main.rs
│   │
│   ├── deb-reader/
│   │   ├── archive.rs
│   │   ├── control.rs
│   │   └── payload.rs
│   │
│   ├── package-ir/
│   │   ├── package.rs
│   │   ├── dependency.rs
│   │   ├── files.rs
│   │   └── scripts.rs
│   │
│   ├── dependency-resolver/
│   │   ├── parser.rs
│   │   ├── mapper.rs
│   │   └── resolver.rs
│   │
│   ├── script-translator/
│   │   ├── analyzer.rs
│   │   └── rules.rs
│   │
│   ├── rpm-generator/
│   │   ├── spec.rs
│   │   └── builder.rs
│   │
│   └── validator/
│       ├── metadata.rs
│       ├── manifest.rs
│       └── compatibility.rs
│
├── profiles/
│   ├── fedora/
│   │   └── dependencies.json
│   ├── rhel/
│   │   └── dependencies.json
│   └── opensuse/
│       └── dependencies.json
│
├── tests/
│   ├── fixtures/
│   ├── parser_tests.rs
│   └── conversion_tests.rs
|
│# will make it later 
└── docs/
    ├── architecture.md
    ├── supported-features.md
    └── limitations.md