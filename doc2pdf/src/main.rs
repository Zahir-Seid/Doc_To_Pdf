use anyhow::{Context, Result};
use clap::Parser;
use std::path::PathBuf;
use std::process::Command;

/// A CLI tool to convert DOC and DOCX files to PDF efficiently
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Input file path (DOC or DOCX)
    #[arg(short, long)]
    input: PathBuf,

    /// Output file path (PDF). If not specified, uses input filename with .pdf extension
    #[arg(short, long)]
    output: Option<PathBuf>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Validate input file exists
    if !args.input.exists() {
        anyhow::bail!("Input file does not exist: {:?}", args.input);
    }

    // Determine output path
    let output_path = match args.output {
        Some(path) => path,
        None => {
            let mut path = args.input.clone();
            path.set_extension("pdf");
            path
        }
    };

    // Check file extension and convert
    let extension = args.input.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();

    match extension.as_str() {
        "docx" => convert_docx_to_pdf(&args.input, &output_path)?,
        "doc" => convert_doc_to_pdf(&args.input, &output_path)?,
        _ => anyhow::bail!("Unsupported file format. Please provide a .doc or .docx file."),
    }

    println!("Successfully converted {:?} to {:?}", args.input, output_path);
    Ok(())
}

/// Convert DOCX to PDF using LibreOffice in headless mode (most efficient native approach)
fn convert_docx_to_pdf(input: &PathBuf, output: &PathBuf) -> Result<()> {
    // Check if libreoffice is available
    if which::which("libreoffice").is_err() {
        anyhow::bail!(
            "LibreOffice is not installed or not in PATH. \n\
             Please install LibreOffice: \n\
             - Ubuntu/Debian: sudo apt-get install libreoffice\n\
             - macOS: brew install libreoffice\n\
             - Windows: Download from https://www.libreoffice.org/download/"
        );
    }

    let output_dir = output.parent()
        .context("Invalid output path")?;

    let status = Command::new("libreoffice")
        .args([
            "--headless",
            "--convert-to", "pdf",
            "--outdir", output_dir.to_str().context("Invalid output directory")?,
            input.to_str().context("Invalid input path")?,
        ])
        .status()
        .context("Failed to execute LibreOffice")?;

    if !status.success() {
        anyhow::bail!("LibreOffice conversion failed with exit code: {:?}", status.code());
    }

    // LibreOffice outputs to the same filename as input but with .pdf extension
    // We need to rename it if the user specified a different output name
    let default_output = {
        let mut path = input.clone();
        path.set_extension("pdf");
        path
    };

    if default_output != *output {
        std::fs::rename(&default_output, output)
            .context("Failed to rename output file")?;
    }

    Ok(())
}

/// Convert DOC to PDF using LibreOffice in headless mode
fn convert_doc_to_pdf(input: &PathBuf, output: &PathBuf) -> Result<()> {
    // Check if libreoffice is available
    if which::which("libreoffice").is_err() {
        anyhow::bail!(
            "LibreOffice is not installed or not in PATH. \n\
             Please install LibreOffice: \n\
             - Ubuntu/Debian: sudo apt-get install libreoffice\n\
             - macOS: brew install libreoffice\n\
             - Windows: Download from https://www.libreoffice.org/download/"
        );
    }

    let output_dir = output.parent()
        .context("Invalid output path")?;

    let status = Command::new("libreoffice")
        .args([
            "--headless",
            "--convert-to", "pdf",
            "--outdir", output_dir.to_str().context("Invalid output directory")?,
            input.to_str().context("Invalid input path")?,
        ])
        .status()
        .context("Failed to execute LibreOffice")?;

    if !status.success() {
        anyhow::bail!("LibreOffice conversion failed with exit code: {:?}", status.code());
    }

    // LibreOffice outputs to the same filename as input but with .pdf extension
    // We need to rename it if the user specified a different output name
    let default_output = {
        let mut path = input.clone();
        path.set_extension("pdf");
        path
    };

    if default_output != *output {
        std::fs::rename(&default_output, output)
            .context("Failed to rename output file")?;
    }

    Ok(())
}
