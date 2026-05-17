use std::fmt;

use crate::fs::feature::xattr;
use crate::options::flags;
use crate::options::metadata::{self, Category, OptionMeta, TakesValue};
use crate::options::parser::MatchedFlags;


/// All the information needed to display the help text, which depends
/// on which features are enabled and whether the user only wants to
/// see one section’s help.
#[derive(PartialEq, Eq, Debug, Copy, Clone)]
pub struct HelpString;

impl HelpString {

    /// Determines how to show help, if at all, based on the user’s
    /// command-line arguments. This one works backwards from the other
    /// ‘deduce’ functions, returning Err if help needs to be shown.
    ///
    /// We don’t do any strict-mode error checking here: it’s OK to give
    /// the --help or --long flags more than once. Actually checking for
    /// errors when the user wants help is kind of petty!
    pub fn deduce(matches: &MatchedFlags<'_>) -> Option<Self> {
        if matches.count(&flags::HELP) > 0 {
            Some(Self)
        }
        else {
            None
        }
    }
}

impl fmt::Display for HelpString {

    /// Format this help options into an actual string of help
    /// text to be displayed to the user.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        write!(f, "Usage:\n  exa [options] [files...]\n\n")?;

        Self::write_category(f, Category::Meta, "META OPTIONS")?;
        Self::write_category(f, Category::Display, "DISPLAY OPTIONS")?;
        Self::write_category(f, Category::Filter, "FILTERING AND SORTING OPTIONS")?;

        // Sort field notes - derived from metadata
        if let Some(sort_opt) = metadata::ALL_OPTIONS.iter().find(|o| o.long == "sort") {
            if let TakesValue::Necessary(Some(values)) = sort_opt.takes_value {
                writeln!(f, "  Valid sort fields:         {}", Self::format_sort_fields(values))?;
                writeln!(f, "                             date, time, old, and new all refer to modified.")?;
            }
        }

        Self::write_category(f, Category::LongView, "LONG VIEW OPTIONS")?;

        if cfg!(feature = "git") {
            writeln!(f, "  --git                list each file's Git status, if tracked or ignored")?;
        }

        if xattr::ENABLED {
            writeln!(f, "  -@, --extended       list each file's extended attributes and sizes")?;
        }

        writeln!(f)
    }
}

impl HelpString {
    fn write_category(f: &mut fmt::Formatter<'_>, category: Category, title: &str) -> Result<(), fmt::Error> {
        writeln!(f, "{}", title)?;

        for opt in metadata::options_in_category(category) {
            // Skip options that require features not enabled
            if let Some(feature) = opt.feature {
                if feature == "git" && !cfg!(feature = "git") {
                    continue;
                }
            }

            // Skip options that are handled separately (git, extended)
            if opt.long == "git" || opt.long == "extended" {
                continue;
            }

            // Skip aliases (colour, colour-scale) - they are handled by their primary option
            if opt.long == "colour" || opt.long == "colour-scale" {
                continue;
            }

            Self::write_option(f, opt)?;
        }

        writeln!(f)?;
        Ok(())
    }

    fn write_option(f: &mut fmt::Formatter<'_>, opt: &OptionMeta) -> Result<(), fmt::Error> {
        let mut line = String::new();
        line.push_str("  ");

        // Short option
        if let Some(short) = opt.short {
            line.push_str(&format!("-{}, ", short as char));
        } else {
            line.push_str("    ");
        }

        // Long option with aliases
        if opt.long == "color" {
            line.push_str("--colo[u]r");
        } else if opt.long == "color-scale" {
            line.push_str("--colo[u]r-scale");
        } else {
            line.push_str(&format!("--{}", opt.long));
        }

        // Value placeholder
        if let TakesValue::Necessary(_) = opt.takes_value {
            if opt.long == "level" {
                line.push_str(" DEPTH");
            } else if opt.long == "sort" {
                line.push_str(" SORT_FIELD");
            } else if opt.long == "ignore-glob" {
                line.push_str(" GLOBS");
            } else if opt.long == "time" {
                line.push_str(" FIELD");
            } else {
                line.push_str(" WHEN");
            }
        }

        // Padding to align descriptions
        let padding = if line.len() < 22 {
            22 - line.len()
        } else {
            2
        };
        line.push_str(&" ".repeat(padding));

        // Help text
        line.push_str(opt.help);

        // Add valid values for options that take them
        if let TakesValue::Necessary(Some(values)) = opt.takes_value {
            if opt.long == "color" || opt.long == "colour" {
                line.push_str(&format!(" ({})", values.join(", ")));
            } else if opt.long == "time" {
                // Only show full names, not short aliases
                let display_values: Vec<&str> = values.iter()
                    .filter(|v| v.len() > 2)  // Skip short aliases
                    .copied()
                    .collect();
                line.push_str(&format!(" ({})", display_values.join(", ")));
            } else if opt.long == "time-style" {
                line.push_str(&format!(" ({})", values.join(", ")));
            }
        }

        writeln!(f, "{}", line)?;
        Ok(())
    }

    fn format_sort_fields(values: &[&str]) -> String {
        // Filter to primary field names (not aliases) and format
        let primary: Vec<&str> = values.iter()
            .filter(|v| {
                // Keep primary names only, not aliases
                matches!(**v, "name" | "Name" | "extension" | "Extension" | "size" |
                         "type" | "modified" | "changed" | "accessed" | "created" |
                         "inode" | "none")
            })
            .copied()
            .collect();

        // Format into lines with proper wrapping
        let mut result = String::new();
        let mut current_line = String::new();
        let indent = "                             ";

        for (i, val) in primary.iter().enumerate() {
            if i == 0 {
                current_line.push_str(val);
            } else {
                let next = format!(", {}", val);
                if current_line.len() + next.len() > 50 {
                    result.push_str(&current_line);
                    result.push_str(",\n");
                    result.push_str(indent);
                    current_line = val.to_string();
                } else {
                    current_line.push_str(&next);
                }
            }
        }
        result.push_str(&current_line);
        if result.ends_with(",") {
            result.pop();
        }
        result.push('.');
        result
    }
}


#[cfg(test)]
mod test {
    use crate::options::{Options, OptionsResult};
    use std::ffi::OsStr;

    #[test]
    fn help() {
        let args = vec![ OsStr::new("--help") ];
        let opts = Options::parse(args, &None);
        assert!(matches!(opts, OptionsResult::Help(_)));
    }

    #[test]
    fn help_with_file() {
        let args = vec![ OsStr::new("--help"), OsStr::new("me") ];
        let opts = Options::parse(args, &None);
        assert!(matches!(opts, OptionsResult::Help(_)));
    }

    #[test]
    fn unhelpful() {
        let args = vec![];
        let opts = Options::parse(args, &None);
        assert!(! matches!(opts, OptionsResult::Help(_)))  // no help when --help isn’t passed
    }
}
