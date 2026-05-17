//! Generate shell completions and man pages from the unified option metadata.
//!
//! This script reads the option metadata from src/options/metadata.rs and
//! generates:
//! - completions/bash/exa
//! - completions/zsh/_exa
//! - completions/fish/exa.fish
//! - man/exa.1.md
//!
//! Usage: cargo run --bin generate-docs

use std::fs;


// Re-export the metadata from the main crate.
// The metadata module is intentionally kept free of dependencies so it can be
// used by this build script.
#[path = "../src/options/metadata.rs"]
mod metadata;

use metadata::{Category, OptionMeta, ALL_OPTIONS};


fn main() {
    println!("Generating documentation from option metadata...");

    generate_flags();
    generate_bash_completion();
    generate_zsh_completion();
    generate_fish_completion();
    generate_man_page();

    println!("Done!");
}


fn generate_flags() {
    let mut out = String::new();
    out.push_str("//! Command-line flag definitions.\n");
    out.push_str("//!\n");
    out.push_str("//! THIS FILE IS AUTO-GENERATED FROM src/options/metadata.rs\n");
    out.push_str("//! DO NOT EDIT MANUALLY - run `cargo run --bin generate-docs` to regenerate.\n\n");

    out.push_str("use crate::options::parser::{Args, Arg, TakesValue};\n\n");
    out.push_str("use crate::options::metadata;\n");
    out.push_str("pub use metadata::ALL_OPTIONS;\n\n\n");

    // Generate individual flag constants
    for opt in ALL_OPTIONS {
        let name = opt.const_name;
        out.push_str(&format!("pub static {}: &Arg = &Arg {{\n", name));
        if let Some(short) = opt.short {
            out.push_str(&format!("    short: Some(b'{}'),\n", short as char));
        } else {
            out.push_str("    short: None,\n");
        }
        out.push_str(&format!("    long: \"{}\",\n", opt.long));
        out.push_str(&format!("    takes_value: {},\n", takes_value_to_string(opt.takes_value)));
        out.push_str("};\n\n");
    }

    // Generate ALL_ARGS
    out.push_str("/// All arguments for parsing.\n");
    out.push_str("pub static ALL_ARGS: Args = Args(&[\n");
    for opt in ALL_OPTIONS {
        let name = opt.const_name;
        out.push_str(&format!("    {},\n", name));
    }
    out.push_str("]);\n");

    fs::write("src/options/flags.rs", out).unwrap();
    println!("  Generated src/options/flags.rs");
}


fn takes_value_to_string(tv: metadata::TakesValue) -> String {
    match tv {
        metadata::TakesValue::Forbidden => "TakesValue::Forbidden".to_string(),
        metadata::TakesValue::Necessary(None) => "TakesValue::Necessary(None)".to_string(),
        metadata::TakesValue::Necessary(Some(values)) => {
            format!("TakesValue::Necessary(Some(&{:?}))", values)
        }
    }
}


fn generate_bash_completion() {
    let mut out = String::new();
    out.push_str("_exa()\n{\n");
    out.push_str("    cur=${COMP_WORDS[COMP_CWORD]}\n");
    out.push_str("    prev=${COMP_WORDS[COMP_CWORD-1]}\n\n");

    out.push_str("    case \"$prev\" in\n");
    out.push_str("        -'?'|--help|-v|--version)\n");
    out.push_str("            return\n");
    out.push_str("            ;;\n\n");

    // Options with values
    for opt in ALL_OPTIONS {
        if let metadata::TakesValue::Necessary(_) = opt.takes_value {
            if opt.long == "color" || opt.long == "colour" {
                out.push_str("        --colour|--color)\n");
                out.push_str("            COMPREPLY=( $( compgen -W 'always auto automatic never' -- \"$cur\" ) )\n");
                out.push_str("            return\n");
                out.push_str("            ;;\n");
            } else if opt.long == "level" {
                out.push_str("        -L|--level)\n");
                out.push_str("            COMPREPLY=( $( compgen -W '{0..9}' -- \"$cur\" ) )\n");
                out.push_str("            return\n");
                out.push_str("            ;;\n");
            } else if opt.long == "sort" {
                if let metadata::TakesValue::Necessary(Some(values)) = opt.takes_value {
                    out.push_str(&format!("            COMPREPLY=( $( compgen -W '{} --' -- \"$cur\" ) )\n", values.join(" ")));
                }
                out.push_str("            return\n");
                out.push_str("            ;;\n");
            } else if opt.long == "time" {
                if let metadata::TakesValue::Necessary(Some(values)) = opt.takes_value {
                    let display_values: Vec<&str> = values.iter()
                        .filter(|v| v.len() > 2)  // Skip short aliases
                        .copied()
                        .collect();
                    out.push_str(&format!("            COMPREPLY=( $( compgen -W '{} --' -- \"$cur\" ) )\n", display_values.join(" ")));
                }
                out.push_str("            return\n");
                out.push_str("            ;;\n");
            } else if opt.long == "time-style" {
                if let metadata::TakesValue::Necessary(Some(values)) = opt.takes_value {
                    out.push_str(&format!("            COMPREPLY=( $( compgen -W '{} --' -- \"$cur\" ) )\n", values.join(" ")));
                }
                out.push_str("            return\n");
                out.push_str("            ;;\n");
            }
        }
    }

    out.push_str("    esac\n\n");

    out.push_str("    case \"$cur\" in\n");
    out.push_str("        # _parse_help doesn't pick up short options when they are on the same line than long options\n");
    out.push_str("        --*)\n");
    out.push_str("            # colo[u]r isn't parsed correctly so we filter these options out and add them by hand\n");
    out.push_str("            parse_help=$( exa --help | grep -oE ' (\\-\\-[[:alnum:]@-]+)' | tr -d ' ' | grep -v '\\-\\-colo' )\n");
    out.push_str("            completions=$( echo '--color --colour --color-scale --colour-scale' $parse_help )\n");
    out.push_str("            COMPREPLY=( $( compgen -W \"$completions\" -- \"$cur\" ) )\n");
    out.push_str("            ;;\n\n");

    out.push_str("        -*)\n");
    out.push_str("            completions=$( exa --help | grep -oE ' (\\-[[:alnum:]@])' | tr -d ' ' )\n");
    out.push_str("            COMPREPLY=( $( compgen -W \"$completions\" -- \"$cur\" ) )\n");
    out.push_str("            ;;\n\n");

    out.push_str("        *)\n");
    out.push_str("            _filedir\n");
    out.push_str("            ;;\n");
    out.push_str("    esac\n");
    out.push_str("} &&\n");
    out.push_str("complete -o filenames -o bashdefault -F _exa exa\n");

    fs::write("completions/bash/exa", out).unwrap();
    println!("  Generated completions/bash/exa");
}


fn generate_zsh_completion() {
    let mut out = String::new();
    out.push_str("#compdef exa\n\n");
    out.push_str("# Save this file as _exa in /usr/local/share/zsh/site-functions or in any\n");
    out.push_str("# other folder in $fpath.  E.g. save it in a folder called ~/.zfunc and add a\n");
    out.push_str("# line containing `fpath=(~/.zfunc $fpath)` somewhere before `compinit` in your\n");
    out.push_str("# ~/.zshrc.\n\n");

    out.push_str("__exa() {\n");
    out.push_str("    # Give completions using the `_arguments` utility function with\n");
    out.push_str("    # `-s` for option stacking like `exa -ab` for `exa -a -b` and\n");
    out.push_str("    # `-S` for delimiting options with `--` like in `exa -- -a`.\n");
    out.push_str("    _arguments -s -S \\\n");

    for opt in ALL_OPTIONS {
        if opt.long == "colour" || opt.long == "colour-scale" {
            continue;
        }

        let mut line = String::from("        ");

        // Handle special cases for color options
        if opt.long == "color" {
            line.push_str("        --colo{,u}r=\"[When to use terminal colours]:(when):(always auto automatic never)\" \\\n");
            out.push_str(&line);
            continue;
        }
        if opt.long == "color-scale" {
            line.push_str("        --colo{,u}r-scale\"[Highlight levels of file sizes distinctly]\" \\\n");
            out.push_str(&line);
            continue;
        }

        // Short option if present
        if let Some(short) = opt.short {
            line.push_str(&format!("{{-{},--{}}}", short as char, opt.long));
        } else {
            line.push_str(&format!("--{}", opt.long));
        }

        // Help text
        line.push_str(&format!("\"[{}]\"", opt.help));

        // Value if needed
        if let metadata::TakesValue::Necessary(_values) = opt.takes_value {
            if opt.long == "level" {
                line.push_str("+[Limit the depth of recursion]");
            } else if opt.long == "sort" {
                if let metadata::TakesValue::Necessary(Some(values)) = opt.takes_value {
                    line.push_str(&format!(":[Which field to sort by]:(sort field):({})", values.join(" ")));
                }
            } else if opt.long == "time" {
                if let metadata::TakesValue::Necessary(Some(values)) = opt.takes_value {
                    let display_values: Vec<&str> = values.iter()
                        .filter(|v| v.len() > 2)  // Skip short aliases
                        .copied()
                        .collect();
                    line.push_str(&format!(":[Which time field to show]:(time field):({})", display_values.join(" ")));
                }
            } else if opt.long == "time-style" {
                if let metadata::TakesValue::Necessary(Some(values)) = opt.takes_value {
                    line.push_str(&format!(":[How to format timestamps]:(time style):({})", values.join(" ")));
                }
            } else if opt.long == "ignore-glob" {
                line.push_str(":[Ignore files that match these glob patterns]");
            }
        }

        line.push_str(" \\\n");
        out.push_str(&line);
    }

    out.push_str("        '*:filename:_files'\n");
    out.push_str("}\n\n");
    out.push_str("__exa\n");

    fs::write("completions/zsh/_exa", out).unwrap();
    println!("  Generated completions/zsh/_exa");
}


fn generate_fish_completion() {
    let mut out = String::new();

    for opt in ALL_OPTIONS {
        if opt.long == "colour" || opt.long == "colour-scale" {
            continue;
        }

        let mut line = String::from("complete -c exa");

        if let Some(short) = opt.short {
            line.push_str(&format!(" -s '{}'", short as char));
        }

        if opt.long == "color" {
            line.push_str(" -l 'color' -l 'colour'");
        } else if opt.long == "color-scale" {
            line.push_str(" -l 'color-scale' -l 'colour-scale'");
        } else {
            line.push_str(&format!(" -l '{}'", opt.long));
        }

        line.push_str(&format!(" -d \"{}\"", opt.help));

        if let metadata::TakesValue::Necessary(values) = opt.takes_value {
            if opt.long == "color" || opt.long == "colour" {
                line.push_str(" -x -a \"\n");
                line.push_str("    always\\t'Always use colour'\n");
                line.push_str("    auto\\t'Use colour if standard output is a terminal'\n");
                line.push_str("    automatic\\t'Same as auto'\n");
                line.push_str("    never\\t'Never use colour'\n");
                line.push_str("\"");
            } else if opt.long == "level" {
                line.push_str(" -x -a \"1 2 3 4 5 6 7 8 9\"");
            } else if opt.long == "sort" {
                line.push_str(" -x -a \"\n");
                if let Some(vals) = values {
                    for val in vals {
                        line.push_str(&format!("    {}\\t'Sort by {}'\n", val, val));
                    }
                }
                line.push_str("\"");
            } else if opt.long == "time" {
                line.push_str(" -x -a \"\n");
                if let Some(vals) = values {
                    let display_values: Vec<&str> = vals.iter()
                        .filter(|v| v.len() > 2)  // Skip short aliases
                        .copied()
                        .collect();
                    for val in display_values {
                        line.push_str(&format!("    {}\\t'Display {} time'\n", val, val));
                    }
                }
                line.push_str("\"");
            } else if opt.long == "time-style" {
                line.push_str(" -x -a \"\n");
                line.push_str("    default\\t'Use the default time style'\n");
                line.push_str("    iso\\t'Display brief ISO timestamps'\n");
                line.push_str("    long-iso\\t'Display longer ISO timestaps, up to the minute'\n");
                line.push_str("    full-iso\\t'Display full ISO timestamps, up to the nanosecond'\n");
                line.push_str("\"");
            } else if opt.long == "ignore-glob" {
                line.push_str(" -r");
            }
        }

        out.push_str(&line);
        out.push_str("\n");
    }

    fs::write("completions/fish/exa.fish", out).unwrap();
    println!("  Generated completions/fish/exa.fish");
}


fn generate_man_page() {
    let mut out = String::new();
    out.push_str("% exa(1) v0.10.1\n\n");
    out.push_str("<!-- This is the exa(1) man page, written in Markdown. -->\n");
    out.push_str("<!-- This file is auto-generated from src/options/metadata.rs. -->\n");
    out.push_str("<!-- Do not edit manually. Run `cargo run --bin generate-docs` to regenerate. -->\n\n\n");

    out.push_str("NAME\n====\n\nexa — a modern replacement for ls\n\n\n");

    out.push_str("SYNOPSIS\n========\n\n`exa [options] [files...]`\n\n");
    out.push_str("**exa** is a modern replacement for `ls`.\n");
    out.push_str("It uses colours for information by default, helping you distinguish between many types of files, such as whether you are the owner, or in the owning group.\n\n");
    out.push_str("It also has extra features not present in the original `ls`, such as viewing the Git status for a directory, or recursing into directories with a tree view.\n\n\n");

    out.push_str("EXAMPLES\n========\n\n");
    out.push_str("`exa`\n: Lists the contents of the current directory in a grid.\n\n");
    out.push_str("`exa --oneline --reverse --sort=size`\n: Displays a list of files with the largest at the top.\n\n");
    out.push_str("`exa --long --header --inode --git`\n: Displays a table of files with a header, showing each file's metadata, inode, and Git status.\n\n");
    out.push_str("`exa --long --tree --level=3`\n: Displays a tree of files, three levels deep, as well as each file's metadata.\n\n\n");

    // DISPLAY OPTIONS
    out.push_str("DISPLAY OPTIONS\n===============\n\n");
    for opt in options_in_category(Category::Display) {
        if opt.long == "colour" || opt.long == "colour-scale" {
            continue;
        }
        write_man_option(&mut out, opt);
    }
    out.push_str("\n");

    // FILTERING AND SORTING OPTIONS
    out.push_str("FILTERING AND SORTING OPTIONS\n=============================\n\n");
    for opt in options_in_category(Category::Filter) {
        write_man_option(&mut out, opt);
    }
    out.push_str("\n");

    // LONG VIEW OPTIONS
    out.push_str("LONG VIEW OPTIONS\n=================\n\n");
    out.push_str("These options are available when running with `--long` (`-l`):\n\n");
    for opt in options_in_category(Category::LongView) {
        if opt.long == "git" || opt.long == "extended" {
            continue;
        }
        write_man_option(&mut out, opt);
    }

    // Special cases for git and extended
    out.push_str("`--git`  [if exa was built with git support]\n");
    out.push_str(": List each file's Git status, if tracked.\n\n");
    out.push_str("This adds a two-character column indicating the staged and unstaged statuses respectively. The status character can be '`-`' for not modified, '`M`' for a modified file, '`N`' for a new file, '`D`' for deleted, '`R`' for renamed, '`T`' for type-change, '`I`' for ignored, and '`U`' for conflicted.\n\n");
    out.push_str("Directories will be shown to have the status of their contents, which is how 'deleted' is possible: if a directory contains a file that has a certain status, it will be shown to have that status.\n\n");

    out.push_str("`-@`, `--extended`\n");
    out.push_str(": List each file's extended attributes and sizes.\n\n\n");

    // ENVIRONMENT VARIABLES
    out.push_str("ENVIRONMENT VARIABLES\n=====================\n\n");
    out.push_str("exa responds to the following environment variables:\n\n");
    out.push_str("## `COLUMNS`\n\n");
    out.push_str("Overrides the width of the terminal, in characters.\n\n");
    out.push_str("For example, '`COLUMNS=80 exa`' will show a grid view with a maximum width of 80 characters.\n\n");
    out.push_str("This option won't do anything when exa's output doesn't wrap, such as when using the `--long` view.\n\n");

    out.push_str("## `EXA_STRICT`\n\n");
    out.push_str("Enables _strict mode_, which will make exa error when two command-line options are incompatible.\n\n");
    out.push_str("Usually, options can override each other going right-to-left on the command line, so that exa can be given aliases: creating an alias '`exa=exa --sort=ext`' then running '`exa --sort=size`' with that alias will run '`exa --sort=ext --sort=size`', and the sorting specified by the user will override the sorting specified by the alias.\n\n");
    out.push_str("In strict mode, the two options will not co-operate, and exa will error.\n\n");
    out.push_str("This option is intended for use with automated scripts and other situations where you want to be certain you're typing in the right command.\n\n");

    out.push_str("## `EXA_GRID_ROWS`\n\n");
    out.push_str("Limits the grid-details view ('`exa --grid --long`') so it's only activated when at least the given number of rows of output would be generated.\n\n");
    out.push_str("With widescreen displays, it's possible for the grid to look very wide and sparse, on just one or two lines with none of the columns lining up.\n");
    out.push_str("By specifying a minimum number of rows, you can only use the view if it's going to be worth using.\n\n");

    out.push_str("## `EXA_ICON_SPACING`\n\n");
    out.push_str("Specifies the number of spaces to print between an icon (see the '`--icons`' option) and its file name.\n\n");
    out.push_str("Different terminals display icons differently, as they usually take up more than one character width on screen, so there's no \"standard\" number of spaces that exa can use to separate an icon from text. One space may place the icon too close to the text, and two spaces may place it too far away. So the choice is left up to the user to configure depending on their terminal emulator.\n\n");

    out.push_str("## `NO_COLOR`\n\n");
    out.push_str("Disables colours in the output (regardless of its value). Can be overridden by `--color` option.\n\n");
    out.push_str("See `https://no-color.org/` for details.\n\n");

    out.push_str("## `LS_COLORS`, `EXA_COLORS`\n\n");
    out.push_str("Specifies the colour scheme used to highlight files based on their name and kind, as well as highlighting metadata and parts of the UI.\n\n");
    out.push_str("For more information on the format of these environment variables, see the `exa_colors(5)` manual page.\n\n\n");

    out.push_str("EXIT STATUSES\n=============\n\n");
    out.push_str("0\n: If everything goes OK.\n\n");
    out.push_str("1\n: If there was an I/O error during operation.\n\n");
    out.push_str("3\n: If there was a problem with the command-line arguments.\n\n\n");

    out.push_str("AUTHOR\n======\n\n");
    out.push_str("exa is maintained by Benjamin 'ogham' Sago and many other contributors.\n\n");
    out.push_str("**Website:** `https://the.exa.website/` \\\\\n");
    out.push_str("**Source code:** `https://github.com/ogham/exa` \\\\\n");
    out.push_str("**Contributors:** `https://github.com/ogham/exa/graphs/contributors`\n\n\n");

    out.push_str("SEE ALSO\n========\n\n- `exa_colors(5)`\n");

    fs::write("man/exa.1.md", out).unwrap();
    println!("  Generated man/exa.1.md");
}


fn write_man_option(out: &mut String, opt: &OptionMeta) {
    // Skip feature-gated options in man page (they're documented separately)
    if opt.feature.is_some() {
        return;
    }

    let mut line = String::new();
    line.push_str("`");

    if let Some(short) = opt.short {
        line.push_str(&format!("-{}`, `--{}", short as char, opt.long));
    } else {
        line.push_str(&format!("--{}", opt.long));
    }

    if let metadata::TakesValue::Necessary(_) = opt.takes_value {
        if opt.long == "color" || opt.long == "colour" {
            line.push_str("=WHEN");
        } else if opt.long == "level" {
            line.push_str("=DEPTH");
        } else if opt.long == "sort" {
            line.push_str("=SORT_FIELD");
        } else if opt.long == "ignore-glob" {
            line.push_str("=GLOBS");
        } else if opt.long == "time" {
            line.push_str("=WORD");
        } else if opt.long == "time-style" {
            line.push_str("=STYLE");
        }
    }

    line.push_str("`\n");
    out.push_str(&line);
    out.push_str(&format!(": {}.\n", opt.help));

    if let Some(desc) = opt.man_description {
        out.push_str(&format!("{}\n", desc));
    }

    out.push_str("\n");
}


fn options_in_category(category: Category) -> impl Iterator<Item = &'static OptionMeta> {
    ALL_OPTIONS.iter().copied().filter(move |o| o.category == category)
}
