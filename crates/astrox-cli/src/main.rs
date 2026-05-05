use anyhow::{Context, Result};
use astrox_core::cleanup::{delete_all_pv, scan_pv};
use astrox_core::collection::CollectionManager;
use astrox_core::fs::DataDir;
use astrox_core::game::MaiMai;
use astrox_core::import::{import_level, ImportOptions};
use astrox_core::index::ChartIndex;
use astrox_core::validate::validate_references;
use clap::{Parser, Subcommand};
use std::io::{self, Write};

/// AstroDX Collection Helper — manage maimai DX chart collections.
#[derive(Parser)]
#[command(name = "astrox-cli", version = "0.2.0")]
struct Cli {
    /// Path to the data directory (must contain levels/ and collections/)
    #[arg(short, long, default_value = "./mai")]
    data_dir: String,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List all charts
    List,
    /// Search charts by name, title, or artist
    Search {
        /// Search query
        query: String,
        /// Filter by difficulty value (e.g., "12+")
        #[arg(short, long)]
        by_difficulty: Option<String>,
    },
    /// Show detailed info for a chart
    Info {
        /// The level ID (folder name)
        level_id: String,
    },
    /// List all tag collections
    Tags,
    /// Add a level to a tag collection
    Tag {
        level_id: String,
        #[arg(short, long)]
        collection: String,
    },
    /// Remove a level from a tag collection
    Untag {
        level_id: String,
        #[arg(short, long)]
        collection: String,
    },
    /// Import a level from an input folder
    Import {
        input_path: String,
        #[arg(long)]
        no_strip_pv: bool,
        #[arg(short, long)]
        auto_tag: Option<String>,
        #[arg(long)]
        overwrite: bool,
    },
    /// Scan and optionally delete pv.mp4 files
    CleanupPv {
        #[arg(long)]
        scan_only: bool,
        #[arg(long)]
        yes: bool,
    },
    /// Validate manifest references
    Validate,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let data_dir = DataDir::new(&cli.data_dir)
        .with_context(|| format!("Failed to open data directory: {}", cli.data_dir))?;
    let game = MaiMai;

    match cli.command {
        Commands::List => {
            let index = ChartIndex::build(&data_dir, &game)?;
            println!("Total: {} charts\n", index.len());
            for chart in index.all() {
                let diffs: Vec<String> = chart
                    .difficulties
                    .iter()
                    .map(|(idx, val)| format!("{}={}", idx.display_name(), val))
                    .collect();
                println!(
                    "  {} — {} [{}] | {}",
                    chart.level_id,
                    chart.title,
                    chart.artist,
                    diffs.join(", ")
                );
            }
        }
        Commands::Search {
            query,
            by_difficulty,
        } => {
            let index = ChartIndex::build(&data_dir, &game)?;
            let results: Vec<&astrox_core::types::ChartMeta> = if let Some(diff) = &by_difficulty {
                index
                    .filter_by_difficulty(diff)
                    .into_iter()
                    .filter(|c| {
                        c.level_id.to_lowercase().contains(&query.to_lowercase())
                            || c.title.to_lowercase().contains(&query.to_lowercase())
                    })
                    .collect()
            } else {
                index.search(&query)
            };

            println!("Found {} results for \"{}\":\n", results.len(), query);
            for chart in &results {
                println!("  {} — {} [{}]", chart.level_id, chart.title, chart.artist);
            }
        }
        Commands::Info { level_id } => {
            let index = ChartIndex::build(&data_dir, &game)?;
            let chart = index
                .get(&level_id)
                .with_context(|| format!("Chart not found: {}", level_id))?;

            println!("Song: {} — {}", chart.title, chart.artist);
            if let Some(bpm) = chart.whole_bpm {
                println!("BPM: {}", bpm);
            }
            println!("\nDifficulties:");
            for (idx, val) in &chart.difficulties {
                let charter = chart
                    .charters
                    .get(idx)
                    .map(|c| format!(" ({})", c))
                    .unwrap_or_default();
                println!("  {}: {}{}", idx.display_name(), val, charter);
            }
            if !chart.extra.is_empty() {
                println!("\nExtra:");
                for (k, v) in &chart.extra {
                    println!("  {}: {}", k, v);
                }
            }
        }
        Commands::Tags => {
            let mgr = CollectionManager::new(&data_dir);
            let tags = mgr.list_all()?;
            println!("Total: {} tags\n", tags.len());
            for tag in &tags {
                println!("  {} ({} songs)", tag.name, tag.song_count);
            }
        }
        Commands::Tag {
            level_id,
            collection,
        } => {
            let mgr = CollectionManager::new(&data_dir);
            mgr.tag(&level_id, &collection)
                .with_context(|| format!("Failed to tag {} into {}", level_id, collection))?;
            println!("Tagged {} → {}", level_id, collection);
        }
        Commands::Untag {
            level_id,
            collection,
        } => {
            let mgr = CollectionManager::new(&data_dir);
            mgr.untag(&level_id, &collection)
                .with_context(|| format!("Failed to untag {} from {}", level_id, collection))?;
            println!("Untagged {} from {}", level_id, collection);
        }
        Commands::Import {
            input_path,
            no_strip_pv,
            auto_tag,
            overwrite,
        } => {
            let options = ImportOptions {
                strip_pv: !no_strip_pv,
                auto_tags: auto_tag.into_iter().collect(),
                overwrite,
            };
            let result = import_level(&data_dir, std::path::Path::new(&input_path), &options)
                .with_context(|| format!("Failed to import from {}", input_path))?;
            println!(
                "Imported {} ({} files copied, {} skipped)",
                result.level_id,
                result.files_copied.len(),
                result.files_skipped.len(),
            );
        }
        Commands::CleanupPv { scan_only, yes } => {
            let files = scan_pv(&data_dir).context("Failed to scan for pv.mp4 files")?;
            if scan_only {
                println!("Found {} pv.mp4 files:\n", files.len());
                for f in &files {
                    let size_kb = f.size as f64 / 1024.0;
                    println!("  {} ({:.1} KB)", f.level_id, size_kb);
                }
            } else {
                if files.is_empty() {
                    println!("No pv.mp4 files found. Nothing to clean up.");
                } else {
                    println!("Found {} pv.mp4 files to delete:\n", files.len());
                    for f in &files {
                        let size_kb = f.size as f64 / 1024.0;
                        println!("  {} ({:.1} KB)", f.level_id, size_kb);
                    }
                    if !yes {
                        print!("\nDelete these files? [y/N] ");
                        io::stdout().flush()?;
                        let mut input = String::new();
                        io::stdin().read_line(&mut input)?;
                        let input = input.trim().to_lowercase();
                        if input != "y" && input != "yes" {
                            println!("Aborted.");
                            std::process::exit(1);
                        }
                    }
                    let report =
                        delete_all_pv(&data_dir).context("Failed to delete pv.mp4 files")?;
                    let total_kb = report.bytes_freed as f64 / 1024.0;
                    println!(
                        "Deleted {} files (total {:.1} KB)",
                        report.files_deleted, total_kb,
                    );
                }
            }
        }
        Commands::Validate => {
            let index = ChartIndex::build(&data_dir, &game)?;
            let broken =
                validate_references(&data_dir, &index).context("Failed to validate references")?;
            if broken.is_empty() {
                println!("All references valid");
            } else {
                println!("Found {} broken references:\n", broken.len());
                for b in &broken {
                    println!("  {} → {}", b.collection_name, b.broken_level_id);
                }
            }
        }
    }

    Ok(())
}
