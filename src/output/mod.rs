mod cell;
mod escape;
mod tree;

pub mod details;
pub mod file_name;
pub mod grid;
pub mod grid_details;
pub mod icons;
pub mod lines;
pub mod render;
pub mod summary;
pub mod table;
pub mod time;

pub use self::cell::{TextCell, TextCellContents, DisplayWidth};
pub use self::escape::escape;

use std::io::{self, Write};

use crate::fs::{Dir, File};
use crate::fs::feature::git::GitCache;
use crate::fs::filter::FileFilter;
use crate::options::Profile;
use crate::output::summary::render_scientific_summary;
use crate::theme::Theme;


/// The **view** contains all information about how to format output.
#[derive(Debug)]
pub struct View {
    pub mode: Mode,
    pub width: TerminalWidth,
    pub file_style: file_name::Options,
}


/// The **mode** is the "type" of output.
#[derive(PartialEq, Eq, Debug)]
#[allow(clippy::large_enum_variant)]
pub enum Mode {
    Grid(grid::Options),
    Details(details::Options),
    GridDetails(grid_details::Options),
    Lines,
}


/// The width of the terminal requested by the user.
#[derive(PartialEq, Eq, Debug, Copy, Clone)]
pub enum TerminalWidth {

    /// The user requested this specific number of columns.
    Set(usize),

    /// Look up the terminal size at runtime.
    Automatic,
}

impl TerminalWidth {
    pub fn actual_terminal_width(self) -> Option<usize> {
        // All of stdin, stdout, and stderr could not be connected to a
        // terminal, but we’re only interested in stdout because it’s
        // where the output goes.

        match self {
            Self::Set(width)  => Some(width),
            Self::Automatic   => terminal_size::terminal_size().map(|(w, _)| w.0.into()),
        }
    }
}


/// Unified render entry point. Handles scientific summary first,
/// then delegates to the specific view renderer.
pub struct Render<'a> {
    pub dir: Option<&'a Dir>,
    pub files: Vec<File<'a>>,
    pub theme: &'a Theme,
    pub file_style: &'a file_name::Options,
    pub mode: &'a Mode,
    pub console_width: Option<usize>,
    pub filter: &'a FileFilter,
    pub git_ignoring: bool,
    pub git: Option<&'a GitCache>,
    pub recurse: Option<crate::fs::dir_action::RecurseOptions>,
    pub profile: Profile,
}

impl<'a> Render<'a> {
    pub fn render<W: Write>(mut self, w: &mut W) -> io::Result<()> {
        let summary_stats = self.collect_summary_stats();
        render_scientific_summary(w, &summary_stats, self.profile)?;

        let files = self.files;
        let theme = self.theme;
        let file_style = self.file_style;
        let filter = self.filter;

        match (self.mode, self.console_width) {
            (Mode::Grid(ref opts), Some(console_width)) => {
                let r = grid::Render { files, theme, file_style, opts, console_width, filter };
                r.render(w)
            }

            (Mode::Grid(_), None) |
            (Mode::Lines,   _)    => {
                let r = lines::Render { files, theme, file_style, filter };
                r.render(w)
            }

            (Mode::Details(ref opts), _) => {
                let r = details::Render {
                    dir: self.dir,
                    files,
                    theme,
                    file_style,
                    opts,
                    recurse: self.recurse,
                    filter,
                    git_ignoring: self.git_ignoring,
                    git: self.git,
                };
                r.render(w)
            }

            (Mode::GridDetails(ref opts), Some(console_width)) => {
                let r = grid_details::Render {
                    dir: self.dir,
                    files,
                    theme,
                    file_style,
                    grid: &opts.grid,
                    details: &opts.details,
                    filter,
                    row_threshold: opts.row_threshold,
                    git_ignoring: self.git_ignoring,
                    git: self.git,
                    console_width,
                };
                r.render(w)
            }

            (Mode::GridDetails(ref opts), None) => {
                let details_opts = opts.to_details_options();
                let r = details::Render {
                    dir: self.dir,
                    files,
                    theme,
                    file_style,
                    opts: &details_opts,
                    recurse: self.recurse,
                    filter,
                    git_ignoring: self.git_ignoring,
                    git: self.git,
                };
                r.render(w)
            }
        }
    }

    /// Collect summary statistics for all files that will be rendered,
    /// following the same recursion/filter rules as the actual renderer.
    fn collect_summary_stats(&mut self) -> summary::SummaryStats {
        let mut stats = summary::SummaryStats::new();

        match self.mode {
            Mode::Details(_) => {
                if let Some(ref recurse) = self.recurse {
                    if recurse.tree {
                        for file in self.files.iter() {
                            self.collect_stats_recursive(file, recurse, &mut stats, 0);
                        }
                        return stats;
                    }
                }
            }
            _ => {}
        }

        for file in &self.files {
            summary::collect_file_stats(file, &mut stats);
        }
        stats
    }

    fn collect_stats_recursive(
        &self,
        file: &File<'_>,
        recurse: &crate::fs::dir_action::RecurseOptions,
        stats: &mut summary::SummaryStats,
        depth: usize,
    ) {
        summary::collect_file_stats(file, stats);

        if file.is_directory() && !recurse.is_too_deep(depth) {
            if let Ok(dir) = file.to_dir() {
                let mut children: Vec<File<'_>> = dir
                    .files(self.filter.dot_filter, self.git, self.git_ignoring)
                    .filter_map(|f| f.ok())
                    .collect();
                self.filter.filter_child_files(&mut children);

                for child in &children {
                    self.collect_stats_recursive(child, recurse, stats, depth + 1);
                }
            }
        }
    }
}
