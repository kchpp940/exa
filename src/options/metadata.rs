//! Unified option metadata system - THE single source of truth.
//!
//! This module defines ALL command-line options. Every other part of the
//! codebase (parser, help text, shell completions, man pages, error messages)
//! MUST derive their option information from this module.
//!
//! This module is intentionally kept free of dependencies on other parts of
//! the crate so it can be used by build scripts and code generators.
//!
//! To add or modify an option:
//! 1. Add/modify the definition in the `define_options!` macro below
//! 2. Run `cargo run --bin generate-docs` to update completions and man pages
//!
//! DO NOT modify options in any other file - they will be overwritten.


/// Whether an option takes a value, and if so, what values are valid.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum TakesValue {
    /// The option does not take a value
    Forbidden,
    /// The option must take a value, optionally with a list of valid choices
    Necessary(Option<Values>),
}


/// A list of legal choices for an argument-taking option.
pub type Values = &'static [&'static str];


/// Option category for grouping in help output and man pages.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Category {
    Meta,
    Display,
    Filter,
    LongView,
}


/// Completion hint for shell completion scripts.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum CompletionHint {
    Flag,
    Filename,
    Directory,
    Number,
}


/// Complete metadata for a single command-line option.
#[derive(Debug, Clone)]
pub struct OptionMeta {
    /// The constant name used in Rust code (e.g., "ONE_LINE")
    pub const_name: &'static str,

    /// Short option character (e.g., b'l' for -l)
    pub short: Option<u8>,

    /// Long option name (e.g., "long" for --long)
    pub long: &'static str,

    /// Alternative long option names (e.g., "colour" for "color")
    pub aliases: &'static [&'static str],

    /// Whether this option takes a value
    pub takes_value: TakesValue,

    /// Category for grouping in help output
    pub category: Category,

    /// Short description for help and completions
    pub help: &'static str,

    /// Longer description for man page (optional)
    pub man_description: Option<&'static str>,

    /// Hint for shell completion
    pub completion: CompletionHint,

    /// Whether this option requires a feature flag
    pub feature: Option<&'static str>,

    /// Whether this option only makes sense with --long
    pub long_only: bool,
}


// Helper macro to convert short option bytes
const fn short_opt(c: &str) -> Option<u8> {
    let bytes = c.as_bytes();
    if bytes.len() == 1 {
        Some(bytes[0])
    } else {
        None
    }
}


macro_rules! define_options {
    ($($name:ident: {
        const_name: $const_name:expr,
        short: $short:expr,
        long: $long:expr,
        aliases: [$($alias:expr),*],
        takes_value: $takes:expr,
        category: $category:expr,
        help: $help:expr,
        man_description: $man_desc:expr,
        completion: $completion:expr,
        feature: $feature:expr,
        long_only: $long_only:expr,
    }),* $(,)?) => {

        $(
            pub static $name: OptionMeta = OptionMeta {
                const_name: $const_name,
                short: $short,
                long: $long,
                aliases: &[$($alias),*],
                takes_value: $takes,
                category: $category,
                help: $help,
                man_description: $man_desc,
                completion: $completion,
                feature: $feature,
                long_only: $long_only,
            };
        )*

        pub static ALL_OPTIONS: &[&OptionMeta] = &[
            $(&$name),*
        ];
    };
}


// =========================================
// ALL OPTIONS DEFINED HERE - SINGLE SOURCE OF TRUTH
// =========================================

const COLOURS: Values = &["always", "auto", "automatic", "never"];
const SORTS: Values = &[
    "name", "filename", "Name", "Filename",
    ".name", ".filename", ".Name", ".Filename",
    "size", "filesize", "ext", "extension", "Ext", "Extension",
    "date", "time", "mod", "modified", "new", "newest",
    "age", "old", "oldest",
    "ch", "changed", "acc", "accessed", "cr", "created",
    "inode", "type", "none",
];
const TIMES: Values = &["mod", "modified", "ch", "changed", "acc", "accessed", "cr", "created"];
const TIME_STYLES: Values = &["default", "iso", "long-iso", "full-iso"];

define_options! {
    VERSION: {
        const_name: "VERSION",
        short: short_opt("v"),
        long: "version",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Meta,
        help: "show version of exa",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    HELP: {
        const_name: "HELP",
        short: short_opt("?"),
        long: "help",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Meta,
        help: "show list of command-line options",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },

    ONE_LINE: {
        const_name: "ONE_LINE",
        short: short_opt("1"),
        long: "oneline",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Display,
        help: "display one entry per line",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    LONG: {
        const_name: "LONG",
        short: short_opt("l"),
        long: "long",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Display,
        help: "display extended file metadata as a table",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    GRID: {
        const_name: "GRID",
        short: short_opt("G"),
        long: "grid",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Display,
        help: "display entries as a grid (default)",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    ACROSS: {
        const_name: "ACROSS",
        short: short_opt("x"),
        long: "across",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Display,
        help: "sort the grid across, rather than downwards",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    RECURSE: {
        const_name: "RECURSE",
        short: short_opt("R"),
        long: "recurse",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Display,
        help: "recurse into directories",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    TREE: {
        const_name: "TREE",
        short: short_opt("T"),
        long: "tree",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Display,
        help: "recurse into directories as a tree",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    CLASSIFY: {
        const_name: "CLASSIFY",
        short: short_opt("F"),
        long: "classify",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Display,
        help: "display type indicator by file names",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    COLOR: {
        const_name: "COLOR",
        short: None,
        long: "color",
        aliases: ["colour"],
        takes_value: TakesValue::Necessary(Some(COLOURS)),
        category: Category::Display,
        help: "when to use terminal colours",
        man_description: Some("Valid settings are 'always', 'auto', 'automatic', and 'never'."),
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    COLOUR: {
        const_name: "COLOUR",
        short: None,
        long: "colour",
        aliases: [],
        takes_value: TakesValue::Necessary(Some(COLOURS)),
        category: Category::Display,
        help: "when to use terminal colours",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    COLOR_SCALE: {
        const_name: "COLOR_SCALE",
        short: None,
        long: "color-scale",
        aliases: ["colour-scale"],
        takes_value: TakesValue::Forbidden,
        category: Category::Display,
        help: "highlight levels of file sizes distinctly",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    COLOUR_SCALE: {
        const_name: "COLOUR_SCALE",
        short: None,
        long: "colour-scale",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Display,
        help: "highlight levels of file sizes distinctly",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    ICONS: {
        const_name: "ICONS",
        short: None,
        long: "icons",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Display,
        help: "display icons",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    NO_ICONS: {
        const_name: "NO_ICONS",
        short: None,
        long: "no-icons",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Display,
        help: "don't display icons (always overrides --icons)",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },

    ALL: {
        const_name: "ALL",
        short: short_opt("a"),
        long: "all",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Filter,
        help: "show hidden and 'dot' files",
        man_description: Some("Use this twice to also show the '.' and '..' directories."),
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    LIST_DIRS: {
        const_name: "LIST_DIRS",
        short: short_opt("d"),
        long: "list-dirs",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Filter,
        help: "list directories as files; don't list their contents",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    LEVEL: {
        const_name: "LEVEL",
        short: short_opt("L"),
        long: "level",
        aliases: [],
        takes_value: TakesValue::Necessary(None),
        category: Category::Filter,
        help: "limit the depth of recursion",
        man_description: None,
        completion: CompletionHint::Number,
        feature: None,
        long_only: false,
    },
    REVERSE: {
        const_name: "REVERSE",
        short: short_opt("r"),
        long: "reverse",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Filter,
        help: "reverse the sort order",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    SORT: {
        const_name: "SORT",
        short: short_opt("s"),
        long: "sort",
        aliases: [],
        takes_value: TakesValue::Necessary(Some(SORTS)),
        category: Category::Filter,
        help: "which field to sort by",
        man_description: Some("Valid sort fields are 'name', 'Name', 'extension', 'Extension', 'size', 'modified', 'changed', 'accessed', 'created', 'inode', 'type', and 'none'. The 'modified' sort field has the aliases 'date', 'time', and 'newest', and its reverse order has the aliases 'age' and 'oldest'."),
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    DIRS_FIRST: {
        const_name: "DIRS_FIRST",
        short: None,
        long: "group-directories-first",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Filter,
        help: "list directories before other files",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    ONLY_DIRS: {
        const_name: "ONLY_DIRS",
        short: short_opt("D"),
        long: "only-dirs",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Filter,
        help: "list only directories",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    IGNORE_GLOB: {
        const_name: "IGNORE_GLOB",
        short: short_opt("I"),
        long: "ignore-glob",
        aliases: [],
        takes_value: TakesValue::Necessary(None),
        category: Category::Filter,
        help: "glob patterns (pipe-separated) of files to ignore",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: false,
    },
    GIT_IGNORE: {
        const_name: "GIT_IGNORE",
        short: None,
        long: "git-ignore",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::Filter,
        help: "ignore files mentioned in '.gitignore'",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: Some("git"),
        long_only: false,
    },

    BINARY: {
        const_name: "BINARY",
        short: short_opt("b"),
        long: "binary",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "list file sizes with binary prefixes",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    BYTES: {
        const_name: "BYTES",
        short: short_opt("B"),
        long: "bytes",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "list file sizes in bytes, without any prefixes",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    GROUP: {
        const_name: "GROUP",
        short: short_opt("g"),
        long: "group",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "list each file's group",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    NUMERIC: {
        const_name: "NUMERIC",
        short: short_opt("n"),
        long: "numeric",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "list numeric user and group IDs",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    HEADER: {
        const_name: "HEADER",
        short: short_opt("h"),
        long: "header",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "add a header row to each column",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    INODE: {
        const_name: "INODE",
        short: short_opt("i"),
        long: "inode",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "list each file's inode number",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    LINKS: {
        const_name: "LINKS",
        short: short_opt("H"),
        long: "links",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "list each file's number of hard links",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    MODIFIED: {
        const_name: "MODIFIED",
        short: short_opt("m"),
        long: "modified",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "use the modified timestamp field",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    CHANGED: {
        const_name: "CHANGED",
        short: None,
        long: "changed",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "use the changed timestamp field",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    BLOCKS: {
        const_name: "BLOCKS",
        short: short_opt("S"),
        long: "blocks",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "show number of file system blocks",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    TIME: {
        const_name: "TIME",
        short: short_opt("t"),
        long: "time",
        aliases: [],
        takes_value: TakesValue::Necessary(Some(TIMES)),
        category: Category::LongView,
        help: "which timestamp field to list",
        man_description: Some("Valid timestamp fields are 'modified', 'changed', 'accessed', and 'created'."),
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    ACCESSED: {
        const_name: "ACCESSED",
        short: short_opt("u"),
        long: "accessed",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "use the accessed timestamp field",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    CREATED: {
        const_name: "CREATED",
        short: short_opt("U"),
        long: "created",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "use the created timestamp field",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    TIME_STYLE: {
        const_name: "TIME_STYLE",
        short: None,
        long: "time-style",
        aliases: [],
        takes_value: TakesValue::Necessary(Some(TIME_STYLES)),
        category: Category::LongView,
        help: "how to format timestamps",
        man_description: Some("Valid timestamp styles are 'default', 'iso', 'long-iso', and 'full-iso'."),
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    NO_PERMISSIONS: {
        const_name: "NO_PERMISSIONS",
        short: None,
        long: "no-permissions",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "suppress the permissions field",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    NO_FILESIZE: {
        const_name: "NO_FILESIZE",
        short: None,
        long: "no-filesize",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "suppress the filesize field",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    NO_USER: {
        const_name: "NO_USER",
        short: None,
        long: "no-user",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "suppress the user field",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    NO_TIME: {
        const_name: "NO_TIME",
        short: None,
        long: "no-time",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "suppress the time field",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    GIT: {
        const_name: "GIT",
        short: None,
        long: "git",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "list each file's Git status, if tracked or ignored",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: Some("git"),
        long_only: true,
    },
    EXTENDED: {
        const_name: "EXTENDED",
        short: short_opt("@"),
        long: "extended",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "list each file's extended attributes and sizes",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
    OCTAL: {
        const_name: "OCTAL",
        short: None,
        long: "octal-permissions",
        aliases: [],
        takes_value: TakesValue::Forbidden,
        category: Category::LongView,
        help: "list each file's permission in octal format",
        man_description: None,
        completion: CompletionHint::Flag,
        feature: None,
        long_only: true,
    },
}


/// Return all options in a given category.
pub fn options_in_category(category: Category) -> impl Iterator<Item = &'static OptionMeta> {
    ALL_OPTIONS.iter().copied().filter(move |o| o.category == category)
}
