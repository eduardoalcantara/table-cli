use serde_json::{json, Value};

use crate::config::Config;
use crate::domain::{BorderStyle, ColorScope, TableAlignment, TableFormat};
use crate::parser::parse_table;
use crate::renderer::render_with_style;

pub fn handle_line(line: &str, config: &Config) -> Option<String> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    let request: Value = match serde_json::from_str(line) {
        Ok(value) => value,
        Err(_) => return Some(error_response(Value::Null, -32700, "Parse error")),
    };
    let method = request.get("method").and_then(Value::as_str).unwrap_or("");
    let id = request.get("id").cloned();
    if id.is_none() {
        return None;
    }
    let id = id.unwrap_or(Value::Null);
    let params = request.get("params").cloned().unwrap_or(Value::Null);
    Some(dispatch(method, id, &params, config))
}

pub fn serve_text(input: &str, config: &Config) -> String {
    let mut out = String::new();
    for line in input.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\n', '\r']);
        if let Some(response) = handle_line(trimmed, config) {
            out.push_str(&response);
            out.push('\n');
        }
    }
    out
}

fn dispatch(method: &str, id: Value, params: &Value, config: &Config) -> String {
    match method {
        "initialize" => result(id, initialize_result()),
        "ping" => result(id, json!({})),
        "tools/list" => result(id, json!({ "tools": [format_table_tool()] })),
        "tools/call" => call_tool(id, params, config),
        "" => error_response(id, -32600, "Invalid Request"),
        _ => error_response(id, -32601, "Method not found"),
    }
}

fn initialize_result() -> Value {
    json!({
        "protocolVersion": "2024-11-05",
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": { "name": "table-cli-mcp", "version": env!("CARGO_PKG_VERSION") }
    })
}

fn format_table_tool() -> Value {
    json!({
        "name": "format_table",
        "description": "Converte uma tabela Markdown ou CSV em uma tabela ASCII com bordas, alinhamento, largura e cores.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "table_content": { "type": "string" },
                "style": { "type": "string", "enum": ["single", "double"] },
                "format": { "type": "string", "enum": ["md", "csv", "auto"] },
                "delimiter": { "type": "string" },
                "align": { "type": "string", "enum": ["left", "center", "right"] },
                "width": { "type": "string" },
                "max_col_width": { "type": "integer" },
                "wrap": { "type": "boolean" },
                "frame_fg": { "type": "string" },
                "frame_bg": { "type": "string" },
                "content_fg": { "type": "string" },
                "content_bg": { "type": "string" },
                "color_scope": { "type": "string", "enum": ["table", "full-line"] },
                "margin_left": { "type": "integer" },
                "padding": { "type": "integer" },
                "no_color": { "type": "boolean" }
            },
            "required": ["table_content"]
        }
    })
}

fn call_tool(id: Value, params: &Value, config: &Config) -> String {
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
    if name != "format_table" {
        return error_response(id, -32602, "Invalid params: ferramenta desconhecida");
    }
    let arguments = params.get("arguments").cloned().unwrap_or(Value::Object(Default::default()));
    let content = match arguments.get("table_content").and_then(Value::as_str) {
        Some(content) => content,
        None => return error_response(id, -32602, "Invalid params: table_content é obrigatório"),
    };
    let config = match apply_arguments(config, &arguments) {
        Ok(config) => config,
        Err(message) => return error_response(id, -32602, &message),
    };
    let table = match parse_table(content, config.format, config.delimiter) {
        Ok(table) => table,
        Err(error) => return error_response(id, -32602, &error.to_string()),
    };
    let rendered = render_with_style(
        &table,
        config.style,
        &config.to_layout_config(),
        &config.colors,
        &config.spacing,
        None,
    );
    result(id, json!({ "content": [{ "type": "text", "text": rendered }] }))
}

fn apply_arguments(base: &Config, arguments: &Value) -> Result<Config, String> {
    let mut config = base.clone();
    if let Some(style) = optional_str(arguments, "style")? {
        config.style = match style {
            "single" => BorderStyle::Single,
            "double" => BorderStyle::Double,
            _ => return Err("style deve ser single ou double".to_string()),
        };
    }
    if let Some(format) = optional_str(arguments, "format")? {
        config.format = match format {
            "md" | "markdown" => TableFormat::Markdown,
            "csv" => TableFormat::Csv,
            "auto" => TableFormat::Auto,
            _ => return Err("format deve ser md, csv ou auto".to_string()),
        };
    }
    if let Some(delimiter) = optional_str(arguments, "delimiter")? {
        let mut chars = delimiter.chars();
        let Some(character) = chars.next() else {
            return Err("delimiter deve ter um caractere".to_string());
        };
        if chars.next().is_some() {
            return Err("delimiter deve ter um caractere".to_string());
        }
        config.delimiter = Some(character);
    }
    if let Some(align) = optional_str(arguments, "align")? {
        config.align = match align {
            "left" => TableAlignment::Left,
            "center" => TableAlignment::Center,
            "right" => TableAlignment::Right,
            _ => return Err("align deve ser left, center ou right".to_string()),
        };
    }
    if let Some(width) = arguments.get("width") {
        config.width = match width {
            Value::String(text) => text.clone(),
            Value::Number(number) => number.to_string(),
            _ => return Err("width deve ser texto ou número".to_string()),
        };
    }
    if let Some(max_col_width) = optional_u16(arguments, "max_col_width")? {
        config.max_col_width = Some(max_col_width);
        config.wrap = true;
    }
    if let Some(wrap) = optional_bool(arguments, "wrap")? {
        config.wrap = wrap;
    }
    for (field, slot) in [
        ("frame_fg", &mut config.colors.frame_fg),
        ("frame_bg", &mut config.colors.frame_bg),
        ("content_fg", &mut config.colors.content_fg),
        ("content_bg", &mut config.colors.content_bg),
    ] {
        if let Some(color) = optional_str(arguments, field)? {
            *slot = Some(color.to_string());
        }
    }
    if let Some(scope) = optional_str(arguments, "color_scope")? {
        config.colors.color_scope = match scope {
            "table" => ColorScope::Table,
            "full-line" => ColorScope::FullLine,
            _ => return Err("color_scope deve ser table ou full-line".to_string()),
        };
    }
    if let Some(margin) = optional_u16(arguments, "margin_left")? {
        config.spacing.margin_left = margin;
    }
    if let Some(padding) = optional_u16(arguments, "padding")? {
        config.spacing.padding_horizontal = padding;
    }
    if let Some(no_color) = optional_bool(arguments, "no_color")? {
        config.colors.no_color = no_color;
    }
    Ok(config)
}

fn optional_str<'a>(value: &'a Value, field: &str) -> Result<Option<&'a str>, String> {
    match value.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(_) => Err(format!("{field} deve ser texto")),
    }
}

fn optional_bool(value: &Value, field: &str) -> Result<Option<bool>, String> {
    match value.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(flag)) => Ok(Some(*flag)),
        Some(_) => Err(format!("{field} deve ser booleano")),
    }
}

fn optional_u16(value: &Value, field: &str) -> Result<Option<u16>, String> {
    match value.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(number)) => number
            .as_u64()
            .and_then(|number| u16::try_from(number).ok())
            .map(Some)
            .ok_or_else(|| format!("{field} deve ser um inteiro positivo")),
        Some(_) => Err(format!("{field} deve ser um inteiro")),
    }
}

fn result(id: Value, value: Value) -> String {
    serde_json::to_string(&json!({ "jsonrpc": "2.0", "id": id, "result": value })).unwrap_or_else(|_| {
        error_response(Value::Null, -32603, "Internal error")
    })
}

fn error_response(id: Value, code: i32, message: &str) -> String {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message }
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn initialize_list_and_call_stay_on_json_rpc() {
        let input = r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"ping"}
{"jsonrpc":"2.0","id":3,"method":"tools/list"}
{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"format_table","arguments":{"table_content":"|id|desc|\n|---|---|\n|1|texto longo repetido texto longo repetido|","align":"center","max_col_width":15,"wrap":true,"style":"double","no_color":true}}}
"#;
        let output = serve_text(input, &Config::default());
        let lines: Vec<_> = output.lines().collect();
        assert_eq!(lines.len(), 4);
        for line in &lines {
            let value: Value = serde_json::from_str(line).unwrap();
            assert_eq!(value["jsonrpc"], "2.0");
            assert!(value.get("result").is_some());
            assert!(!line.contains('┌') || value["result"]["content"][0]["text"].is_string());
        }
        assert_eq!(lines[0].contains("table-cli-mcp"), true);
        let call: Value = serde_json::from_str(lines[3]).unwrap();
        let text = call["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains('║'));
        assert!(text.lines().filter(|line| line.contains('║')).count() > 2);
        assert!(!output.lines().any(|line| !line.trim().starts_with('{')));
    }
}
