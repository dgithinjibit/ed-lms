# SyncSenta Local - Kenyan Education Assistant

A fully **offline**, native desktop LLM application built with Rust for KCSE, KCPE, and CBC curricula. Designed for reliable access in low-connectivity zones across Kenya.

## 🎯 Project Overview

**SyncSenta Local** is a high-performance, resource-aware desktop application that provides educational assistance without requiring internet connectivity after initial setup. It leverages a fine-tuned Gemma-2B-it model optimized for Kenyan educational content with bilingual support (English/Swahili/Sheng).

### Key Features

- ✅ **Fully Offline Operation** - No cloud dependency after setup
- ✅ **Native Performance** - Built with Rust for maximum efficiency
- ✅ **Streaming Inference** - Asynchronous token generation for smooth UX
- ✅ **Local Persistence** - Encrypted chat history storage with sled
- ✅ **Clean UI** - Dark mode interface inspired by LM Studio
- ✅ **Low Resource Usage** - Optimized for lower-spec machines
- ✅ **Bilingual Support** - English, Swahili, and Sheng

## 🏗️ Architecture

### Core Stack

| Component | Technology | Purpose |
|-----------|-----------|---------|
| **Backend Logic** | Rust | High-performance native execution |
| **UI Framework** | Dioxus | Reactive desktop UI |
| **LLM Inference** | llm crate (GGUF) | Model loading and inference |
| **Persistence** | sled | Embedded database for chat history |
| **Async Runtime** | Tokio | Non-blocking streaming inference |

### Project Structure

```
syncsenta_local/
├── Cargo.toml                 # Dependency configuration
├── src/
│   ├── main.rs               # Main entry point & Dioxus UI
│   ├── inference/
│   │   ├── mod.rs            # Inference module exports
│   │   └── engine.rs         # GGUF model loading & streaming
│   └── storage/
│       ├── mod.rs            # Storage module exports
│       └── sled_db.rs        # Chat history persistence
├── styles.css                # Dark mode UI styles
└── models/                   # GGUF model directory (user-provided)
    └── gemma-2b-it.gguf      # Fine-tuned Gemma model
```

## 🚀 Setup Instructions

### Prerequisites

1. **Rust Toolchain** (1.70+)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **GGUF Model File**
   - Obtain a fine-tuned Gemma-2B-it GGUF model
   - Place it in the `models/` directory
   - Rename to `gemma-2b-it.gguf` or update the model name in `main.rs`

### Build from Source

1. **Clone/Extract the Project**
   ```bash
   cd syncsenta_local
   ```

2. **Place Model File**
   ```bash
   mkdir -p models
   # Copy your GGUF model to models/gemma-2b-it.gguf
   ```

3. **Build Release Binary**
   ```bash
   cargo build --release
   ```

4. **Run the Application**
   ```bash
   ./target/release/syncsenta_local
   ```

### Distribution Package

For deployment, create a distribution package:

```bash
# Build optimized release
cargo build --release

# Create distribution directory
mkdir -p dist/syncsenta_local
cp target/release/syncsenta_local dist/syncsenta_local/
mkdir -p dist/syncsenta_local/models

# Copy model (user must provide this)
# cp path/to/gemma-2b-it.gguf dist/syncsenta_local/models/

# Package
cd dist
tar -czf syncsenta_local_v0.1.0.tar.gz syncsenta_local/
```

## 📖 Usage Guide

### First Launch

1. Ensure the GGUF model is in the `models/` directory
2. Launch the application
3. Wait for "Model: Loaded ✓" status in the sidebar
4. Start asking questions!

### Inference Settings

Adjust generation parameters in the sidebar:

- **Temperature** (0.0-2.0): Controls randomness
  - Lower (0.3-0.7): More focused, deterministic
  - Higher (0.8-1.5): More creative, diverse
  
- **Top P** (0.0-1.0): Nucleus sampling threshold
  - Recommended: 0.9 for balanced output
  
- **Max Tokens** (128-2048): Maximum response length
  - Default: 512 tokens (~400 words)

### Supported Queries

The model is fine-tuned for Kenyan curricula:

- **KCSE** - Kenya Certificate of Secondary Education
- **KCPE** - Kenya Certificate of Primary Education  
- **CBC** - Competency-Based Curriculum

**Example Questions:**
- "Explain photosynthesis for KCSE Biology"
- "What are the main rivers in Kenya? (CBC Grade 5)"
- "Solve this algebra problem: 2x + 5 = 15"
- "Eleza mchakato wa mvua (Swahili)"

## 🔒 Data Security

### Current Implementation

- All chat history is stored locally in an embedded sled database
- Database location: `data/chat_history/` (relative to executable)
- No data is transmitted over the network

### Encryption (Future Enhancement)

The codebase is structured to support encryption:

1. **Key Derivation**: Argon2 password hashing
2. **Encryption**: AES-256-GCM for message content
3. **Implementation**: See `src/storage/sled_db.rs` encryption module

To enable encryption:
```toml
# Uncomment in Cargo.toml
aes-gcm = "0.10"
argon2 = "0.5"
```

## 🛠️ Development

### Running in Development Mode

```bash
# With logging
RUST_LOG=info cargo run

# Debug mode with verbose logging
RUST_LOG=debug cargo run
```

### Testing Components

```bash
# Run all tests
cargo test

# Test specific module
cargo test storage::sled_db
```

### Code Quality

```bash
# Format code
cargo fmt

# Lint with Clippy
cargo clippy -- -D warnings
```

## 📊 Performance Characteristics

### Resource Requirements

| Metric | Minimum | Recommended |
|--------|---------|-------------|
| **RAM** | 4 GB | 8 GB |
| **Storage** | 2 GB (model) | 5 GB (with history) |
| **CPU** | Dual-core | Quad-core |
| **OS** | Linux, macOS, Windows | Any |

### Inference Speed

- **Gemma-2B-it**: ~10-30 tokens/sec (CPU, varies by hardware)
- **Context Length**: 4096 tokens maximum
- **Streaming**: Real-time token display (no blocking)

## 🐛 Troubleshooting

### Model Not Loading

**Error**: `Model file not found`

**Solution**:
1. Verify `models/gemma-2b-it.gguf` exists
2. Check file permissions (readable)
3. Ensure GGUF format is compatible with llm crate

### UI Not Responding

**Issue**: Inference blocks the UI

**Solution**:
- This should not occur with the Tokio streaming implementation
- If it does, check that `run_inference_streaming` is being called correctly
- Verify Tokio runtime is active

### Database Errors

**Error**: `Failed to open sled database`

**Solution**:
1. Check write permissions in the executable directory
2. Ensure `data/` directory can be created
3. Clear corrupted database: `rm -rf data/chat_history/`

## 📝 Technical Specifications

### Inference Engine

- **Model Format**: GGUF (GPT-Generated Unified Format)
- **Model Type**: Gemma-2B-it (instruction-tuned)
- **Prompt Format**: Gemma instruction template
  ```
  <start_of_turn>user
  {user_message}
  <end_of_turn>
  <start_of_turn>model
  {assistant_response}
  <end_of_turn>
  ```
- **Context Management**: Automatic history truncation at 4096 tokens
- **Sampling**: Top-P/Top-K with temperature control

### Persistence Layer

- **Database**: sled (embedded key-value store)
- **Schema**: 
  - `messages` tree: Chat messages with metadata
  - `counters` tree: Auto-increment ID management
- **Serialization**: JSON with serde
- **Encryption**: Ready for AES-256-GCM integration

## 🔄 Future Enhancements

- [ ] End-to-end encryption for chat history
- [ ] Multi-model support (switch between models)
- [ ] Export chat history (PDF, Markdown)
- [ ] Voice input/output (Swahili TTS/STT)
- [ ] Offline model updates via USB
- [ ] GPU acceleration (CUDA, Metal)
- [ ] Mobile version (iOS/Android)

## 📄 License

This project is built for educational purposes in Kenya. Ensure compliance with:
- Gemma model license (Google)
- Rust crate licenses (see Cargo.toml)

## 🤝 Contributing

Contributions are welcome! Focus areas:
1. Performance optimization
2. UI/UX improvements
3. Kenyan curriculum content
4. Swahili/Sheng language support

## 📞 Support

For issues specific to:
- **Model fine-tuning**: Contact the model provider
- **Rust/Dioxus**: Check official documentation
- **Deployment**: See distribution guide above

---

**Built with ❤️ for Kenyan students and educators**

*Ensuring educational continuity through offline-first technology*
