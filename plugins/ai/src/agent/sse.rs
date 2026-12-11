//! Shared SSE line parser for provider adapters (`AGT.RTR.210.202.COR`).

/// Parses `data: …` lines from an SSE chunk. Ignores comments and empty lines.
pub fn parse_sse_data_lines(chunk: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in chunk.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("data:") {
            let data = rest.trim();
            if data == "[DONE]" {
                continue;
            }
            if !data.is_empty() {
                out.push(data.to_string());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_openai_style_chunk() {
        let chunk = "data: {\"x\":1}\n\ndata: [DONE]\n";
        let lines = parse_sse_data_lines(chunk);
        assert_eq!(lines, vec!["{\"x\":1}"]);
    }
}
