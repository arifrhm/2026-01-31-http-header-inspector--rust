use anyhow::Result;
use clap::Parser;
use colored::Colorize;
use reqwest::blocking::Client;
use reqwest::header;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum HeaderInspectorError {
    #[error("Invalid URL: {0}")]
    InvalidUrl(String),
    #[error("Request failed: {0}")]
    RequestError(String),
    #[error("Network error: {0}")]
    NetworkError(#[from] reqwest::Error),
}

#[derive(Parser)]
#[command(name = "header-inspector")]
#[command(about = "A production-ready CLI tool for inspecting HTTP headers", long_about = None)]
struct Cli {
    /// URL to inspect
    url: String,

    /// Output file path (optional)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Request method
    #[arg(short, long, default_value_t = "GET")]
    method: String,

    /// Custom headers in format "Name: Value"
    #[arg(short = 'H', long = "header")]
    headers: Vec<String>,

    /// Follow redirects
    #[arg(short, long, default_value_t = false)]
    follow_redirects: bool,

    /// User agent string
    #[arg(short, long)]
    user_agent: Option<String>,

    /// Timeout in seconds
    #[arg(short = 't', long, default_value_t = 30)]
    timeout: u64,
}

struct HeaderInspector {
    client: Client,
}

impl HeaderInspector {
    fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap();
        Self { client }
    }

    fn parse_headers(&self, raw_headers: Vec<String>) -> Result<HashMap<String, String>> {
        let mut headers = HashMap::new();
        for header_str in raw_headers {
            if let Some((name, value)) = header_str.split_once(':') {
                headers.insert(name.trim().to_string(), value.trim().to_string());
            }
        }
        Ok(headers)
    }

    fn fetch_headers(&self, cli: &Cli) -> Result<(reqwest::StatusCode, HashMap<String, String>)> {
        let method = cli.method.to_uppercase();
        let mut request = match method.as_str() {
            "GET" => self.client.get(&cli.url),
            "POST" => self.client.post(&cli.url),
            "PUT" => self.client.put(&cli.url),
            "DELETE" => self.client.delete(&cli.url),
            "HEAD" => self.client.head(&cli.url),
            "OPTIONS" => self.client.options(&cli.url),
            "PATCH" => self.client.patch(&cli.url),
            _ => return Err(HeaderInspectorError::InvalidUrl(format!("Invalid method: {}", method)).into()),
        };

        let custom_headers = self.parse_headers(cli.headers.clone())?;
        for (name, value) in custom_headers {
            request = request.header(name, value);
        }

        if let Some(user_agent) = &cli.user_agent {
            request = request.header(header::USER_AGENT, user_agent.as_str());
        }

        if cli.follow_redirects {
            request = request.follow_redirects(true);
        }

        let response = request.send()?;
        let status = response.status();
        let headers = response
            .headers()
            .iter()
            .map(|(name, value)| {
                (
                    name.to_string(),
                    value.to_str().unwrap_or("N/A").to_string(),
                )
            })
            .collect();

        Ok((status, headers))
    }

    fn display_headers(&self, status: reqwest::StatusCode, headers: HashMap<String, String>) {
        println!("{}", "HTTP Response".bold().cyan());
        println!("{}", format!("Status: {} {}", status.as_str(), status.canonical_reason().unwrap_or("Unknown")).bold().green());
        println!();

        println!("{}", "Response Headers".bold().yellow());
        for (name, value) in headers {
            println!("  {}{}", name, format!(": {}", value).dimmed());
        }
    }

    fn write_to_file(&self, output_path: &PathBuf, status: reqwest::StatusCode, headers: HashMap<String, String>) -> Result<()> {
        let mut output = String::new();
        output.push_str(&format!("HTTP Response\n"));
        output.push_str(&format!("Status: {} {}\n\n", status.as_str(), status.canonical_reason().unwrap_or("Unknown")));
        output.push_str(&format!("Response Headers\n"));
        for (name, value) in headers {
            output.push_str(&format!("{}: {}\n", name, value));
        }

        std::fs::write(output_path, output)?;
        println!();
        println!("{}", format!("Headers written to: {}", output_path.display()).cyan());
        Ok(())
    }

    fn run(&self, cli: &Cli) -> Result<()> {
        let (status, headers) = self.fetch_headers(cli)?;
        
        if let Some(output_path) = &cli.output {
            self.write_to_file(output_path, status, headers)?;
        } else {
            self.display_headers(status, headers);
        }

        Ok(())
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let inspector = HeaderInspector::new();

    match inspector.run(&cli) {
        Ok(()) => Ok(()),
        Err(e) => {
            eprintln!("{}", format!("Error: {}", e).red());
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mockito::{Server, Mock};
    use std::fs;
    use tempfile::tempdir;

    fn create_test_client() -> HeaderInspector {
        HeaderInspector::new()
    }

    #[test]
    fn test_parse_headers() {
        let inspector = create_test_client();
        let raw_headers = vec![
            "Content-Type: application/json".to_string(),
            "Content-Length: 123".to_string(),
            "Cache-Control: max-age=3600".to_string(),
        ];

        let headers = inspector.parse_headers(raw_headers).unwrap();
        assert_eq!(headers.get("Content-Type"), Some(&"application/json".to_string()));
        assert_eq!(headers.get("Content-Length"), Some(&"123".to_string()));
        assert_eq!(headers.get("Cache-Control"), Some(&"max-age=3600".to_string()));
    }

    #[test]
    fn test_fetch_headers_with_mock_server() {
        let server = Server::new();
        let url = format!("{}/headers", &server.url());

        let _mock: Mock = server
            .mock("GET", "/headers")
            .with_status(200)
            .with_header("Content-Type", "application/json")
            .with_header("X-Custom-Header", "custom-value")
            .with_body("{}")
            .create();

        let inspector = create_test_client();
        let cli = Cli {
            url: url.clone(),
            output: None,
            method: "GET".to_string(),
            headers: vec![],
            follow_redirects: false,
            user_agent: None,
            timeout: 30,
        };

        let (status, headers) = inspector.fetch_headers(&cli).unwrap();
        assert_eq!(status, reqwest::StatusCode::OK);
        assert_eq!(headers.get("Content-Type"), Some(&"application/json".to_string()));
        assert_eq!(headers.get("X-Custom-Header"), Some(&"custom-value".to_string()));
    }

    #[test]
    fn test_write_to_file() {
        let inspector = create_test_client();
        let temp_dir = tempdir().unwrap();
        let output_path = temp_dir.path().join("headers.txt");

        let status = reqwest::StatusCode::OK;
        let headers = HashMap::from([
            ("Content-Type".to_string(), "text/html".to_string()),
            ("Server".to_string(), "nginx/1.18.0".to_string()),
        ]);

        inspector.write_to_file(&output_path, status, headers).unwrap();

        let content = fs::read_to_string(&output_path).unwrap();
        assert!(content.contains("Content-Type: text/html"));
        assert!(content.contains("Server: nginx/1.18.0"));
    }

    #[test]
    fn test_parse_invalid_headers() {
        let inspector = create_test_client();
        let raw_headers = vec![
            "InvalidHeaderWithoutColon".to_string(),
            "AnotherInvalid:Value".to_string(),
        ];

        let headers = inspector.parse_headers(raw_headers).unwrap();
        assert!(headers.is_empty());
    }
}
