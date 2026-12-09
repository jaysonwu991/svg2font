mod core;
mod templates;
#[cfg(test)]
mod test_support;
mod utils;

use clap::Parser;

use crate::core::{generate::generate_iconfont, glyphs::GlyphMeta};

const DEFAULT_FONT_NAME: &str = "iconfont";
const DEFAULT_PREFIX: &str = "icon";
const DEFAULT_START_CODEPOINT: u32 = 0xe001;
const DEFAULT_UNITS_PER_EM: i32 = 1024;
const DEFAULT_ASCENT: i32 = 896;
const DEFAULT_DESCENT: i32 = -128;

/// Options for generating icon fonts.
#[derive(Debug, Clone)]
struct GenerateOptions {
    src: String,
    dist: String,
    font_name: String,
    prefix: String,
    start_codepoint: u32,
}

impl Default for GenerateOptions {
    fn default() -> Self {
        Self {
            src: "svg/**/*.svg".to_string(),
            dist: "dist".to_string(),
            font_name: DEFAULT_FONT_NAME.to_string(),
            prefix: DEFAULT_PREFIX.to_string(),
            start_codepoint: DEFAULT_START_CODEPOINT,
        }
    }
}

/// Result of icon font generation.
#[derive(Debug)]
struct GenerateResult {
    glyphs: Vec<GlyphMeta>,
    zip_path: String,
}

/// Error types.
#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("SVG parse error: {0}")]
    SvgParse(String),

    #[error("Font generation error: {0}")]
    FontGeneration(String),

    #[error("Zip creation error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("No SVG files found matching pattern: {0}")]
    NoFilesFound(String),
}

type Result<T> = std::result::Result<T, Error>;

/// SVG to icon font converter
#[derive(Parser, Debug)]
#[command(name = "svg2font")]
#[command(version, about, long_about = None)]
struct Args {
    /// Source SVG files pattern (glob)
    #[arg(short, long, default_value = "svg/**/*.svg")]
    src: String,

    /// Output directory
    #[arg(short, long, default_value = "dist")]
    dist: String,

    /// Font family name
    #[arg(short, long, default_value = "iconfont")]
    font_name: String,

    /// CSS class prefix
    #[arg(short, long, default_value = "icon")]
    prefix: String,

    /// Starting Unicode codepoint (hex)
    #[arg(long, default_value = "e001")]
    start_unicode: String,
}

impl From<Args> for GenerateOptions {
    fn from(args: Args) -> Self {
        let start_codepoint =
            u32::from_str_radix(&args.start_unicode, 16).unwrap_or(DEFAULT_START_CODEPOINT);

        GenerateOptions {
            src: args.src,
            dist: args.dist,
            font_name: args.font_name,
            prefix: args.prefix,
            start_codepoint,
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let options: GenerateOptions = args.into();

    let result = generate_iconfont(options).await?;

    println!(
        "Generated {} icons into {}",
        result.glyphs.len(),
        result.zip_path
    );

    Ok(())
}
