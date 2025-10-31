use std::path::PathBuf;
use clap::Parser;
use my_resume::{Localizable, Result, ResolvedResume, ResumeData, ResumeError, LatexGenerator};
use log::{error, info};

// use tempfile::TempDir;
// use std::process::Command;
// use std::path::Path;
// use std::{fs, io};
// use handlebars::Handlebars;
// use walkdir::WalkDir;

/// Handles the generation of the HTML document from the resume content
// pub struct HtmlGenerator {
//     output_dir: PathBuf,
//     template_dir: PathBuf,
//     temp_dir: TempDir,
// }

// impl HtmlGenerator {
//     /// Create a new HTML generator with the specified output directory
//     pub fn new<P: AsRef<Path>>(output_dir: P) -> Result<Self> {
//         let temp_dir = TempDir::new()
//             .map_err(|e| ResumeError::LatexError(e.to_string()))?;

//         // Copy html files to temp directory
//         let mut template_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
//         template_dir.push("templates/html");
//         if !template_dir.exists() {
//             return Err(ResumeError::TemplateError(
//                 "Template directory not found".to_string(),
//             ));
//         }

//         Ok(HtmlGenerator {
//             output_dir: output_dir.as_ref().to_path_buf(),
//             template_dir,
//             temp_dir,
//         })
//     }

//     /// Generate a LaTeX document from the resume data and compile it to a PDF
//     pub fn generate_pdf(&self, resume: &ResolvedResume, _language: &str) -> Result<PathBuf> {
//         // Create working directory
//         // let work_dir = self.temp_dir.path();
//         let work_dir = PathBuf::from("C:/Users/the4abt/Desktop/my-resume/output");

//         // Copy template files
//         // self.copy_latex_files(work_dir)?;
//         self.copy_files(work_dir.as_path())?;

//         // Generate HTML content
//         let html = self.generate_html(resume)?;

//         // Write HTML to temporary file
//         let html_file = work_dir.join("resume.html");
//         fs::write(&html_file, html)
//             .map_err(|e| ResumeError::FileError(html_file.to_string_lossy().to_string(), e))?;

//         // Compile HTML document
//         self.compile_html(&html_file)?;

//         // Copy generated PDF to output directory
//         let pdf_file = work_dir.join("resume.pdf");
//         let output_file = self.output_dir.join("resume.pdf");
//         fs::copy(&pdf_file, &output_file)
//             .map_err(|e| ResumeError::FileError(output_file.to_string_lossy().to_string(), e))?;

//         Ok(output_file)
//     }

//     /// Populate a HTML template with resume data
//     fn generate_html(&self, resume: &ResolvedResume) -> Result<String> {
//         let mut handlebars = Handlebars::new();

//         // Register the template
//         handlebars.register_template_file("resume", "C:/Users/THE4ABT/Desktop/my-resume/templates/html/index.html").unwrap();

//         // Render the template
//         let latex = handlebars.render("resume", &resume).unwrap();

//         Ok(latex)
//     }

//     fn copy_files(&self, work_dir: &Path) -> Result<()> {
//         // Walk through the directory recursively
//         for entry in WalkDir::new(&self.template_dir) {
//             let entry = entry.map_err(|e| {
//                 let error_string = e.to_string();
//                 let io_error = e
//                     .into_io_error()
//                     .unwrap_or_else(|| io::Error::new(io::ErrorKind::Other, error_string));
//                 ResumeError::FileError(self.template_dir.to_string_lossy().to_string(), io_error)
//             })?;

//             let path = entry.path();

//             if path.is_file() {
//                 // Determine the relative path and destination
//                 let relative_path = path.strip_prefix(&self.template_dir).map_err(|e| {
//                     ResumeError::FileError(
//                         path.to_string_lossy().to_string(),
//                         io::Error::new(io::ErrorKind::Other, e.to_string()),
//                     )
//                 })?;
//                 let destination = work_dir.join(relative_path);

//                 // Create directories as needed
//                 if let Some(parent) = destination.parent() {
//                     fs::create_dir_all(parent).map_err(|e| {
//                         ResumeError::FileError(parent.to_string_lossy().to_string(), e)
//                     })?;
//                 }

//                 // Copy the file
//                 fs::copy(&path, &destination).map_err(|e| {
//                     ResumeError::FileError(path.to_string_lossy().to_string(), e)
//                 })?;
//             }
//         }

    
//         Ok(())
//     }

//     /// Compile the HTML document using wkhtmltopdf
//     fn compile_html(&self, input_file: &Path) -> Result<()> {
//         let work_dir = input_file.parent().unwrap();

//         let status = Command::new("C:/Program Files/wkhtmltopdf/bin/wkhtmltopdf")
//             .current_dir(work_dir)
//             .args([
//                 "--page-size", "A4",
//                 "--margin-top", "10mm",
//                 "--margin-bottom", "10mm",
//                 "--margin-left", "15mm",
//                 "--margin-right", "15mm",
//                 "resume.html",
//                 "resume2.pdf",
//             ])
//             .status()
//             .map_err(|e| ResumeError::LatexError(format!("Failed to run wkhtmltopdf: {}", e)))?;

//         if !status.success() {
//             return Err(ResumeError::LatexError(
//                 "LaTeX compilation failed".to_string(),
//             ));
//         }

//         Ok(())
//     }
// }

/// Command line arguments for the resume generator
#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// Path to the YAML content file
    #[arg(short, long, default_value = "C:/Users/the4abt/desktop/my-resume/resume.yaml")]
    content: PathBuf,

    /// Output directory for generated files
    #[arg(short, long, default_value = "C:/Users/the4abt/desktop/my-resume/output")]
    output: PathBuf,

    /// Language to generate (de or en)
    #[arg(short, long, default_value = "en")]
    language: String,
}

fn main() -> Result<()> {
    // Initialize logging
    // env_logger::init();
    info!("Starting resume generation...");

    // Parse command line arguments
    let args = Args::parse();

    // Read and parse resume content
    let resume = ResumeData::from_file(&args.content)?;
    let resolved = resume.localize(&args.language)?;
    
    // Create LaTeX generator
    let generator = LatexGenerator::new(args.output)?;

    // Generate LaTeX document
    match generator.generate_pdf(&resolved, &args.language) {
        Ok(_) => {
            info!("Resume generated successfully!");
            Ok(())
        }
        Err(e) => {
            error!("Failed to generate resume: {}", e);
            Err(e.into())
        }
    }
}
