use std::process::Command;
use std::{fs, io};
use std::path::{Path, PathBuf};
use tempfile::TempDir;
use walkdir::WalkDir;
use handlebars::Handlebars;
use crate::error::{Result, ResumeError};
use crate::models::ResolvedResume;

/// Handles the generation of the LaTeX document from the resume content
pub struct LatexGenerator {
    output_dir: PathBuf,
    template_dir: PathBuf,
    temp_dir: TempDir,
}

impl LatexGenerator {
    /// Create a new LaTeX generator with the specified output directory
    pub fn new<P: AsRef<Path>>(output_dir: P) -> Result<Self> {
        let temp_dir = TempDir::new()
            .map_err(|e| ResumeError::LatexError(e.to_string()))?;

        // Copy latex files to temp directory
        let template_dir = PathBuf::from("C:/Users/the4abt/Desktop/my-resume/latex");
        if !template_dir.exists() {
            return Err(ResumeError::TemplateError(
                "Template directory not found".to_string(),
            ));
        }

        Ok(LatexGenerator {
            output_dir: output_dir.as_ref().to_path_buf(),
            template_dir,
            temp_dir,
        })
    }

    /// Generate a LaTeX document from the resume data and compile it to a PDF
    pub fn generate_pdf(&self, resume: &ResolvedResume, _language: &str) -> Result<PathBuf> {
        // Create working directory
        // let work_dir = self.temp_dir.path();
        let work_dir = PathBuf::from("C:/Users/the4abt/Desktop/my-resume/output");

        // Copy template files
        // self.copy_latex_files(work_dir)?;
        self.copy_latex_files(work_dir.as_path())?;

        // Generate LaTeX content
        let latex = self.generate_latex(resume)?;

        // Write LaTeX to temporary file
        let tex_file = work_dir.join("resume.tex");
        fs::write(&tex_file, latex)
            .map_err(|e| ResumeError::FileError(tex_file.to_string_lossy().to_string(), e))?;

        // Compile LaTeX document
        self.compile_latex(&tex_file)?;

        // Copy generated PDF to output directory
        let pdf_file = work_dir.join("resume.pdf");
        let output_file = self.output_dir.join("resume.pdf");
        fs::copy(&pdf_file, &output_file)
            .map_err(|e| ResumeError::FileError(output_file.to_string_lossy().to_string(), e))?;

        Ok(output_file)
    }

    /// Populate a LaTeX template with resume data
    fn generate_latex(&self, resume: &ResolvedResume) -> Result<String> {
        let mut handlebars = Handlebars::new();

        // Register the template
        handlebars.register_template_file("resume", "C:/Users/THE4ABT/Desktop/my-resume/latex/templates/sidebar.tex").unwrap();

        // Render the template
        let latex = handlebars.render("resume", &resume).unwrap();

        Ok(latex)
    }

    fn copy_latex_files(&self, work_dir: &Path) -> Result<()> {
        // Walk through the latex directory recursively
        for entry in WalkDir::new(&self.template_dir) {
            let entry = entry.map_err(|e| {
                let error_string = e.to_string();
                let io_error = e
                    .into_io_error()
                    .unwrap_or_else(|| io::Error::new(io::ErrorKind::Other, error_string));
                ResumeError::FileError(self.template_dir.to_string_lossy().to_string(), io_error)
            })?;

            let path = entry.path();

            if path.is_file() {
                // Determine the relative path and destination
                let relative_path = path.strip_prefix(&self.template_dir).map_err(|e| {
                    ResumeError::FileError(
                        path.to_string_lossy().to_string(),
                        io::Error::new(io::ErrorKind::Other, e.to_string()),
                    )
                })?;
                let destination = work_dir.join(relative_path);

                // Create directories as needed
                if let Some(parent) = destination.parent() {
                    fs::create_dir_all(parent).map_err(|e| {
                        ResumeError::FileError(parent.to_string_lossy().to_string(), e)
                    })?;
                }

                // Copy the file
                fs::copy(&path, &destination).map_err(|e| {
                    ResumeError::FileError(path.to_string_lossy().to_string(), e)
                })?;
            }
        }

    
        Ok(())
    }

    /// Compile the LaTeX document using xelatex
    fn compile_latex(&self, tex_file: &Path) -> Result<()> {
        let work_dir = tex_file.parent().unwrap();

        // Run xelatex twice to resolve references
        for _ in 0..2 {
            let status = Command::new("C:/texlive/2024/bin/windows/xelatex")
                .current_dir(work_dir)
                .arg("-interaction=nonstopmode")
                .arg(tex_file.to_string_lossy().replace("\\", "/"))
                .status()
                .map_err(|e| ResumeError::LatexError(format!("Failed to run xelatex: {}", e)))?;

            if !status.success() {
                return Err(ResumeError::LatexError(
                    "LaTeX compilation failed".to_string(),
                ));
            }
        }

        Ok(())
    }
}
