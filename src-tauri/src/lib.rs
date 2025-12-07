mod bigdecimal;
mod expression;
#[tauri::command]
fn calculate_expression(expression: &str) -> String {
    if expression.trim().is_empty() {
        return "Error: Empty expression".to_string();
    }
    let calculator = expression::Calculator::new();
    match calculator.calculate(expression) {
        Ok(result) => result.to_string(),
        Err(err) => format!("Error: {}", err),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![calculate_expression])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
