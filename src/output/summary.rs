use std::collections::HashMap;
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use ansi_term::Style;

use crate::fs::File;
use crate::options::Profile;


/// Collected statistics for scientific summary.
/// This is a separate struct so we can collect stats recursively
/// without holding File references.
#[derive(Default)]
pub struct SummaryStats {
    pub total_files: usize,
    pub total_dirs: usize,
    pub total_hidden: usize,
    pub total_size: u64,
    pub min_size: Option<u64>,
    pub max_size: Option<u64>,
    pub size_buckets: [usize; 6],
    pub ext_counts: HashMap<String, usize>,
    pub mtime_buckets: [usize; 5],
}

impl SummaryStats {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Collect statistics for a single file.
pub fn collect_file_stats(file: &File<'_>, stats: &mut SummaryStats) {
    let is_dir = file.is_directory();

    if is_dir {
        stats.total_dirs += 1;
    } else {
        stats.total_files += 1;
    }

    if file.name.starts_with('.') {
        stats.total_hidden += 1;
    }

    if let Ok(metadata) = std::fs::metadata(&file.path) {
        if !is_dir {
            let size = metadata.len();
            stats.total_size += size;
            stats.min_size = Some(stats.min_size.map_or(size, |m| m.min(size)));
            stats.max_size = Some(stats.max_size.map_or(size, |m| m.max(size)));

            let bucket = match size {
                0..=1_023 => 0,
                1_024..=1_048_575 => 1,
                1_048_576..=1_073_741_823 => 2,
                1_073_741_824..=1_099_511_627_775 => 3,
                1_099_511_627_776..=1_125_899_906_842_624 => 4,
                _ => 5,
            };
            stats.size_buckets[bucket] += 1;
        }

        if let Ok(mtime) = metadata.modified() {
            if let Ok(dur) = mtime.duration_since(UNIX_EPOCH) {
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs() as i64;
                let mtime_secs = dur.as_secs() as i64;
                let age_secs = now - mtime_secs;

                let bucket = match age_secs {
                    0..=86_400 => 0,
                    86_401..=604_800 => 1,
                    604_801..=2_592_000 => 2,
                    2_592_001..=31_536_000 => 3,
                    _ => 4,
                };
                stats.mtime_buckets[bucket] += 1;
            }
        }
    }

    if let Some(ext) = &file.ext {
        *stats.ext_counts.entry(ext.clone()).or_insert(0) += 1;
    } else if !is_dir {
        *stats.ext_counts.entry("(no extension)".to_string()).or_insert(0) += 1;
    }
}

/// Render the scientific summary using collected statistics.
pub fn render_scientific_summary<W: Write>(w: &mut W, stats: &SummaryStats, profile: Profile) -> io::Result<()> {
    if profile != Profile::Scientific {
        return Ok(());
    }

    if stats.total_files == 0 && stats.total_dirs == 0 {
        return Ok(());
    }

    render_summary(w, stats)
}

fn render_summary<W: Write>(w: &mut W, stats: &SummaryStats) -> io::Result<()> {
    let header = Style::new().bold().underline();
    let label = Style::new().bold();

    writeln!(w, "{}", header.paint("Directory Summary"))?;

    writeln!(w, "  {} {}", label.paint("Items:"), stats.total_files + stats.total_dirs)?;
    writeln!(w, "    {} {} files, {} directories",
        Style::new().paint("•"),
        stats.total_files,
        stats.total_dirs)?;
    writeln!(w, "    {} {} hidden (dotfiles)",
        Style::new().paint("•"),
        stats.total_hidden)?;

    if stats.total_files > 0 {
        writeln!(w, "  {} {}", label.paint("Total size:"), format_size(stats.total_size))?;
        if let (Some(min), Some(max)) = (stats.min_size, stats.max_size) {
            writeln!(w, "    {} Range: {} - {}",
                Style::new().paint("•"),
                format_size(min),
                format_size(max))?;
        }
    }

    writeln!(w)?;
    writeln!(w, "{}", header.paint("Size Distribution"))?;
    let size_labels = ["0 B - 1 KiB", "1 KiB - 1 MiB", "1 MiB - 1 GiB", "1 GiB - 1 TiB", "1 TiB - 1 PiB", "> 1 PiB"];
    for (i, label_text) in size_labels.iter().enumerate() {
        let count = stats.size_buckets[i];
        if count > 0 {
            writeln!(w, "  {:<18} {}", label_text, render_bar(count, stats.total_files.max(1)))?;
        }
    }

    writeln!(w)?;
    writeln!(w, "{}", header.paint("Modification Time"))?;
    let time_labels = ["< 1 day", "1-7 days", "7-30 days", "30-365 days", "> 1 year"];
    let total_with_mtime = stats.mtime_buckets.iter().sum::<usize>();
    for (i, label_text) in time_labels.iter().enumerate() {
        let count = stats.mtime_buckets[i];
        if count > 0 {
            writeln!(w, "  {:<18} {}", label_text, render_bar(count, total_with_mtime.max(1)))?;
        }
    }

    if !stats.ext_counts.is_empty() {
        writeln!(w)?;
        writeln!(w, "{}", header.paint("Extension Distribution"))?;
        let mut ext_vec: Vec<_> = stats.ext_counts.iter().collect();
        ext_vec.sort_by(|a, b| b.1.cmp(a.1));

        let total_with_ext = ext_vec.iter().map(|(_, c)| *c).sum::<usize>();
        for (ext, count) in ext_vec.iter().take(10) {
            writeln!(w, "  {:<18} {}", format!(".{}", ext), render_bar(**count, total_with_ext.max(1)))?;
        }
    }

    writeln!(w)?;
    Ok(())
}

fn format_size(bytes: u64) -> String {
    use number_prefix::NumberPrefix;

    match NumberPrefix::decimal(bytes as f64) {
        NumberPrefix::Standalone(b) => format!("{} B", b),
        NumberPrefix::Prefixed(p, n) => {
            if n < 10_f64 {
                format!("{:.1} {}", n, p.symbol())
            } else {
                format!("{:.0} {}", n.round(), p.symbol())
            }
        }
    }
}

fn render_bar(count: usize, total: usize) -> String {
    let bar_width = 30;
    let filled = if total > 0 {
        (count as f64 / total as f64 * bar_width as f64).round() as usize
    } else {
        0
    };
    let pct = if total > 0 {
        (count as f64 / total as f64 * 100.0).round() as usize
    } else {
        0
    };

    let bar: String = "█".repeat(filled) + &"░".repeat(bar_width - filled);
    format!("{} {:>3}% ({})", bar, pct, count)
}
