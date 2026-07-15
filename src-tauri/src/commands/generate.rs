#[tauri::command]
pub fn generate_audio(path: &str) -> Result<String, String> {
    // Call the extract_text_service function
    match crate::services::extract_text_service::extract_text_service(path) {
        Ok(text) => {
            println!("{}", text);
            Ok(text)
        }
        Err(e) => {
            eprintln!("Error during text extraction: {}", e);
            return Err(format!("Error during text extraction: {}", e));
        }
    }
}
