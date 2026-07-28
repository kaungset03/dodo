// use pdf_oxide::{converters::ConversionOptions, PdfDocument};

// pub fn extract_text_service(path: &str) -> Result<String, Box<dyn std::error::Error>> {
//     let doc = PdfDocument::open(path)?;
//     let page_count = doc.page_count()?;
//     let mut extracted_text = String::new();
//     let options = ConversionOptions {
//         detect_headings: true,
//         include_images: false,
//         ..Default::default()
//     };
//     for i in 0..page_count {
//         let text = doc.to_markdown(i, &options)?;
//         let cleaned_text = clean_text_for_audio(&text);
//         extracted_text.push_str(&cleaned_text);
//     }
//     Ok(extracted_text)
// }

// fn clean_text_for_audio(input: &str) -> String {
//     // Basic examples of what you might want to strip
//     let mut text = input.to_string();

//     // Example: Remove URL lines (often found in footers)
//     let re = regex::Regex::new(r"(?m)^https?://\S+$").unwrap();
//     text = re.replace_all(&text, "").to_string();

//     // Example: Remove page numbers (assuming they are on their own line)
//     let re_page = regex::Regex::new(r"(?m)^\d+$").unwrap();
//     text = re_page.replace_all(&text, "").to_string();

//     text
// }

use std::path::Path;

use epub_parser::Epub;

pub fn extract_text_service(path: &str) -> Result<String, Box<dyn std::error::Error>> {
    let extension = std::path::Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_lowercase();

    match extension.as_str() {
        "pdf" => extract_text_from_pdf(path),
        "epub" => extract_text_from_epub(path),
        "docx" => extract_text_from_docx(path),
        "txt" => extract_text_from_txt(path),
        _ => Err(format!("Unsupported file type: {}", extension).into()),
    }
}

fn extract_text_from_pdf(_path: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok("Extracted text from PDF".to_string())
}

fn extract_text_from_epub(path: &str) -> Result<String, Box<dyn std::error::Error>> {
    let epub = Epub::parse(Path::new(path))?;

    for entry in &epub.toc {
        println!("TOC Entry: {} - {}", entry.label, entry.href);
    }

    let mut extracted_text = String::new();
    let pages = epub.pages;
    for page in pages {
        if page.index == 6 {
            extracted_text.push_str(&page.content);
        }
    }

    Ok(extracted_text)
}

fn extract_text_from_docx(_path: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok("Extracted text from DOCX".to_string())
}

fn extract_text_from_txt(_path: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok("Extracted text from TXT".to_string())
}
