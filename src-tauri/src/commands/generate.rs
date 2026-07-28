#[tauri::command]
pub fn generate_audio(path: &str) -> Result<String, String> {
    // Call the extract_text_service function
    match crate::services::extract_text_service::extract_text_service(path) {
        Ok(text) => {
            // Here you would call your audio generation logic with the extracted text
            // For now, we'll just return the extracted text as a placeholder
            Ok(text)
        }
        Err(e) => {
            eprintln!("Error during text extraction: {}", e);
            return Err(format!("Error during text extraction: {}", e));
        }
    }
}
