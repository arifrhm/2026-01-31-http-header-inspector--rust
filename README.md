# Header Inspector

A production-ready Rust CLI tool for inspecting HTTP headers with comprehensive features including custom headers, output file generation, and detailed response information.

## Features

- **Multiple HTTP Methods**: Support for GET, POST, PUT, DELETE, HEAD, OPTIONS, PATCH requests
- **Custom Headers**: Add custom request headers via command-line arguments
- **Output Options**: Display headers to console or save to file
- **User-Agent Customization**: Set custom user-agent strings
- **Redirect Handling**: Follow HTTP redirects automatically
- **Colored Output**: Terminal output with color highlighting for better readability
- **Timeout Control**: Configurable request timeout
- **Comprehensive Error Handling**: Detailed error messages for troubleshooting
- **Unit Tests**: Full test coverage for reliability

## Installation

### From Source

1. Clone the repository:
```bash
git clone https://github.com/example/header-inspector.git
cd header-inspector
```

2. Build the project:
```bash
cargo build --release
```

3. Install the binary:
```bash
cargo install --path .
```

### Usage

#### Basic Usage

Inspect headers for a URL:
```bash
header-inspector https://example.com
```

#### With Custom Method

```bash
header-inspector -m POST https://api.example.com/endpoint
```

#### With Custom Headers

```bash
header-inspector -H "Authorization: Bearer token123" -H "X-API-Key: abc123" https://api.example.com
```

#### Save Headers to File

```bash
header-inspector -o headers.txt https://example.com
```

#### With Custom User-Agent

```bash
header-inspector -u "MyCustomApp/1.0" https://example.com
```

#### With Timeout

```bash
header-inspector -t 60 https://example.com
```

#### Follow Redirects

```bash
header-inspector --follow-redirects https://example.com/redirect-page
```

#### Combine Options

```bash
header-inspector -m POST \
  -H "Content-Type: application/json" \
  -u "MyClient/1.0" \
  -o output.json \
  -t 45 \
  https://api.example.com/data
```

## Command Line Options

| Option | Short | Long | Description | Default |
|--------|-------|------|-------------|---------|
| URL | - | - | Target URL to inspect | Required |
| Output | `-o` | `--output` | Output file path | Console |
| Method | `-m` | `--method` | HTTP method (GET, POST, PUT, DELETE, HEAD, OPTIONS, PATCH) | GET |
| Headers | `-H` | `--header` | Custom headers (format: "Name: Value") | - |
| User-Agent | `-u` | `--user-agent` | Custom user-agent string | - |
| Follow Redirects | `-f` | `--follow-redirects` | Follow HTTP redirects | false |
| Timeout | `-t` | `--timeout` | Request timeout in seconds | 30 |

## Project Structure

```
header-inspector/
├── Cargo.toml          # Project manifest and dependencies
├── README.md           # This file
└── src/
    └── main.rs         # Main application logic
```

## Dependencies

- **clap**: Command-line argument parsing with derive macros
- **reqwest**: HTTP client for making requests
- **colored**: Colored terminal output
- **url**: URL parsing and manipulation
- **anyhow**: Error handling and chainable errors
- **thiserror**: Custom error types

## Error Handling

The tool provides detailed error messages for common issues:

- **Invalid URL**: Checks URL format and provides feedback
- **Network Errors**: Captures and displays connection issues
- **HTTP Errors**: Shows response status codes and messages
- **Invalid Headers**: Validates header format

## Testing

Run the test suite:
```bash
cargo test
```

Run tests with output:
```bash
cargo test -- --nocapture
```

## Development

### Adding New Features

1. Update dependencies in `Cargo.toml`
2. Modify CLI options in `HeaderInspector` struct
3. Implement new functionality in `HeaderInspector` methods
4. Add unit tests
5. Update this README

### Building for Release

```bash
cargo build --release
```

The binary will be located at `target/release/header-inspector`.

## License

MIT License - See LICENSE file for details

## Contributing

Contributions are welcome! Please ensure:

1. All tests pass
2. Code follows Rust style guidelines
3. New features include tests
4. README is updated for new functionality
