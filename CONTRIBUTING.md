# Contributing to HandySTT

Thank you for your interest in contributing to HandySTT! This document provides guidelines and instructions for contributing.

## Code of Conduct

Be respectful, professional, and constructive. We're building something useful together.

## How to Contribute

### Reporting Bugs

1. Check if the bug has already been reported in [Issues](https://github.com/handystt/handystt/issues)
2. If not, create a new issue with:
   - Clear title and description
   - Steps to reproduce
   - Expected vs actual behavior
   - System info (Windows version, HandySTT version)
   - Relevant logs from `C:\ProgramData\HandySTT\logs\handystt.log`

### Suggesting Features

1. Check [Discussions](https://github.com/handystt/handystt/discussions) for similar suggestions
2. Create a new discussion or issue describing:
   - The problem you're solving
   - Your proposed solution
   - Any alternatives you've considered
   - Why this would be useful to others

### Contributing Code

#### Setup Development Environment

1. Install prerequisites:
   - [Rust](https://rustup.rs/) (latest stable)
   - Windows 10/11 SDK
   - Visual Studio Build Tools
   - Git

2. Fork and clone:
   ```bash
   git clone https://github.com/YOUR_USERNAME/handystt.git
   cd handystt
   ```

3. Build:
   ```bash
   cargo build
   ```

4. Run tests:
   ```bash
   cargo test
   ```

5. Run in standalone mode:
   ```bash
   cargo run -- standalone
   ```

#### Development Workflow

1. **Create a branch:**
   ```bash
   git checkout -b feature/your-feature-name
   ```

2. **Make changes:**
   - Write clean, readable code
   - Follow Rust style guidelines (rustfmt)
   - Add tests for new functionality
   - Update documentation as needed

3. **Test your changes:**
   ```bash
   cargo test
   cargo fmt --check
   cargo clippy
   ```

4. **Commit:**
   ```bash
   git add .
   git commit -m "feat: add your feature description"
   ```

   Use conventional commit format:
   - `feat:` - New feature
   - `fix:` - Bug fix
   - `docs:` - Documentation
   - `refactor:` - Code refactoring
   - `test:` - Tests
   - `chore:` - Maintenance

5. **Push and create PR:**
   ```bash
   git push origin feature/your-feature-name
   ```

   Then create a Pull Request on GitHub.

#### Code Style

- Use `rustfmt` for formatting:
  ```bash
  cargo fmt
  ```

- Use `clippy` for linting:
  ```bash
  cargo clippy
  ```

- Write clear comments for complex logic
- Keep functions focused and small
- Use meaningful variable names
- Avoid unwrap() - use proper error handling

#### Testing

- Write unit tests for new functions
- Add integration tests for API endpoints
- Test on Windows 10 and 11
- Verify service installation/uninstallation
- Test with different audio devices

### Documentation

When contributing, update relevant documentation:

- `README.md` - High-level changes
- `docs/API.md` - API changes
- `docs/INSTALL.md` - Installation changes
- Code comments - Complex logic
- CHANGELOG.md - User-facing changes

## Project Structure

```
handystt/
├── src/              # Service source code
│   ├── main.rs       # Entry point
│   ├── service.rs    # Windows service
│   ├── server.rs     # HTTP server
│   ├── transcription.rs  # Model integration
│   ├── audio.rs      # Audio processing
│   ├── config.rs     # Configuration
│   └── logging.rs    # Logging
├── cli/              # CLI tool
├── browser-extension/  # Browser extension
├── installer/        # NSIS installer
├── models/           # Model download scripts
└── docs/             # Documentation
```

## Building Releases

### Debug Build

```bash
cargo build
```

### Release Build

```bash
cargo build --release
```

### Build Installer

```bash
cd installer
"C:\Program Files (x86)\NSIS\makensis.exe" setup.nsi
```

## Testing Checklist

Before submitting a PR, verify:

- [ ] Code compiles without warnings
- [ ] All tests pass
- [ ] Clippy reports no issues
- [ ] Code is formatted (rustfmt)
- [ ] Documentation is updated
- [ ] Service installs correctly
- [ ] Service starts on boot
- [ ] HTTP API works
- [ ] CLI tool works
- [ ] Browser extension works (if applicable)
- [ ] Service stops gracefully
- [ ] Uninstaller works

## Architecture Decisions

### Why Rust?

- Performance (similar to C++)
- Memory safety (no crashes)
- Excellent Windows support
- Strong typing
- Great tooling (Cargo)

### Why Axum?

- Modern async framework
- Type-safe routing
- Excellent performance
- Good middleware support

### Why INT8 Quantization?

- 4x smaller model size
- 2-4x faster inference
- Minimal accuracy loss
- No GPU needed

## Questions?

- 💬 Discussions: https://github.com/handystt/handystt/discussions
- 🐛 Issues: https://github.com/handystt/handystt/issues

Thank you for contributing! 🚀
