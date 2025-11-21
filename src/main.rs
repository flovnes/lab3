use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const ADS_MARK: &str = "lab3_important";

#[derive(Parser)]
#[command(name = "lab3")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Mark { path: PathBuf },
    Unmark { path: PathBuf },
    Find {
        #[arg(long)]
        dir: Option<PathBuf>,
        #[arg(long)]
        ext: Option<String>,
        #[arg(long)]
        name_contains: Option<String>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Mark { path } => mark_file(path)?,
        Commands::Unmark { path } => unmark_file(path)?,
        Commands::Find {
            dir,
            ext,
            name_contains,
        } => find_files(dir, ext, name_contains)?,
    }
    Ok(())
}

fn get_ads_path(path: &Path) -> Result<String> {
    let path_str = path.to_str().context("bad path")?;
    Ok(format!("{}:{}", path_str, ADS_MARK))
}

fn mark_file(path: PathBuf) -> Result<()> {
    if !path.exists() {
        return Err(anyhow::anyhow!("File {:?} does not exist", path));
    }
    
    let abs_path = fs::canonicalize(&path)?;
    let ads_path = get_ads_path(&abs_path)?;

    fs::write(&ads_path, b"true")?;
    
    println!("File marked: {:?}", abs_path);
    Ok(())
}

fn unmark_file(path: PathBuf) -> Result<()> {
    if !path.exists() {
        return Err(anyhow::anyhow!("File {:?} does not exist", path));
    }

    let abs_path = fs::canonicalize(&path)?;
    let ads_path = get_ads_path(&abs_path)?;
    let ads_path_obj = Path::new(&ads_path);

    if ads_path_obj.exists() {
        fs::remove_file(ads_path_obj)?;
        println!("File unmarked: {:?}", abs_path);
    } 

    Ok(())
}

fn find_files(
    dir: Option<PathBuf>,
    ext_filter: Option<String>,
    name_filter: Option<String>,
) -> Result<()> {
    let start_dir = dir.unwrap_or_else(|| std::env::current_dir().unwrap());
    let start_dir_abs = fs::canonicalize(&start_dir).context("Directory not found")?;

    for entry in WalkDir::new(&start_dir_abs).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        
        if !path.is_file() {
            continue;
        }

        let ads_path = match get_ads_path(path) {
            Ok(p) => p,
            Err(_) => continue,
        };

        if !Path::new(&ads_path).exists() {
            continue;
        }

        let abs_path = match fs::canonicalize(path) {
            Ok(p) => p,
            Err(_) => continue, 
        };

        if let Some(ref ext) = ext_filter {
            let file_ext = abs_path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("");
            if file_ext != ext {
                continue;
            }
        }
        
        if let Some(ref part) = name_filter {
            let file_name = abs_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("");
            if !file_name.contains(part) {
                continue;
            }
        }

        println!("{}", abs_path.display());
    }

    Ok(())
}