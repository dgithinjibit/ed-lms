# SyncSenta Local - Setup Guide

## Quick Start (5 Minutes)

This guide will help you get SyncSenta Local running on your computer.

---

## Step 1: Install Rust (One-Time Setup)

### Linux / macOS

Open a terminal and run:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Follow the on-screen instructions, then restart your terminal.

### Windows

1. Download and install Rust from: https://rustup.rs/
2. Follow the installer instructions
3. Restart your terminal/command prompt

**Verify Installation**:
```bash
rustc --version
cargo --version
```

You should see version numbers (e.g., `rustc 1.70.0`).

---

## Step 2: Obtain the GGUF Model

You need a **Gemma-2B-it GGUF model** fine-tuned for Kenyan education.

### Option A: Download from Provider
Contact your model provider or educational institution for the GGUF file.

### Option B: Convert from HuggingFace
If you have a HuggingFace model, convert it to GGUF format:

```bash
# Install llama.cpp (for conversion)
git clone https://github.com/ggerganov/llama.cpp
cd llama.cpp
make

# Convert model (example)
python convert.py /path/to/gemma-2b-it --outfile gemma-2b-it.gguf
```

### File Requirements
- **Format**: GGUF (not GGML or PyTorch)
- **Size**: ~2-4 GB (depending on quantization)
- **Name**: `gemma-2b-it.gguf` (or update in code)

---

## Step 3: Place the Model File

1. Navigate to the `syncsenta_local` directory
2. Create the `models/` directory if it doesn't exist:
   ```bash
   mkdir -p models
   ```
3. Copy your GGUF model into the `models/` directory:
   ```bash
   cp /path/to/your/gemma-2b-it.gguf models/
   ```

**Directory structure should look like**:
```
syncsenta_local/
├── Cargo.toml
├── src/
├── models/
│   └── gemma-2b-it.gguf   ← Your model here
└── README.md
```

---

## Step 4: Build the Application

### Development Build (Faster, for testing)

```bash
cd syncsenta_local
cargo build
```

This will take 5-10 minutes on first run (downloads dependencies).

### Release Build (Optimized, for daily use)

```bash
cargo build --release
```

This takes longer (~10-15 minutes) but produces a faster binary.

---

## Step 5: Run the Application

### Development Mode

```bash
cargo run
```

### Release Mode

```bash
./target/release/syncsenta_local
```

**On Windows**:
```cmd
target\release\syncsenta_local.exe
```

---

## Step 6: Verify Everything Works

1. **Check Model Status**
   - Look at the sidebar
   - You should see "Model: Loaded ✓" (green)
   - If you see "Model: Not Loaded ✗" (red), check Step 3

2. **Send a Test Message**
   - Type in the input box: "Hello, what is photosynthesis?"
   - Click "Send ➤" or press Enter
   - You should see a streaming response appear

3. **Check Chat History**
   - Close and reopen the application
   - Your previous messages should still be there

---

## Troubleshooting

### Problem: "Model file not found"

**Solution**:
1. Verify the file is in `models/gemma-2b-it.gguf`
2. Check the filename matches exactly (case-sensitive)
3. Ensure the file is a valid GGUF file (not corrupted)

**Check with**:
```bash
ls -lh models/
# Should show gemma-2b-it.gguf with size ~2-4 GB
```

### Problem: "Failed to load GGUF model"

**Possible Causes**:
1. **Incompatible GGUF version**: Update llm crate in Cargo.toml
2. **Corrupted file**: Re-download the model
3. **Insufficient RAM**: Close other applications (need 4+ GB free)

**Solution**:
```bash
# Check file integrity
file models/gemma-2b-it.gguf
# Should say "GGUF model file"

# Check available RAM
free -h  # Linux
vm_stat  # macOS
```

### Problem: Compilation Errors

**Common Issues**:

1. **Rust version too old**:
   ```bash
   rustup update
   ```

2. **Missing system dependencies** (Linux):
   ```bash
   # Ubuntu/Debian
   sudo apt install build-essential pkg-config libssl-dev

   # Fedora
   sudo dnf install gcc pkg-config openssl-devel
   ```

3. **Dioxus build errors**:
   ```bash
   cargo clean
   cargo build --release
   ```

### Problem: UI Not Responding

**Solution**:
1. Check terminal for error messages
2. Ensure Tokio runtime is active (should be automatic)
3. Restart the application

### Problem: Slow Inference

**Optimization Tips**:
1. Use release build (not debug)
2. Close other applications
3. Reduce `Max Tokens` in settings (sidebar)
4. Lower `Temperature` for faster, more focused responses

---

## Advanced Configuration

### Change Model Name

Edit `src/main.rs`, line ~90:

```rust
match InferenceEngine::load_model("your-model-name.gguf") {
    // ...
}
```

### Adjust Context Length

Edit `src/inference/engine.rs`, line ~15:

```rust
const MAX_CONTEXT_LENGTH: usize = 2048;  // Reduce for less RAM usage
```

### Change Database Location

Edit `src/storage/sled_db.rs`, line ~60:

```rust
exe_dir.join("my_custom_data_dir").join("chat_history")
```

### Enable Debug Logging

Run with environment variable:

```bash
RUST_LOG=debug cargo run
```

---

## Distribution (Share with Others)

### Create Portable Package

```bash
# Build release binary
cargo build --release

# Create distribution folder
mkdir -p dist/syncsenta_local
cp target/release/syncsenta_local dist/syncsenta_local/
mkdir dist/syncsenta_local/models

# Copy model (if you have distribution rights)
cp models/gemma-2b-it.gguf dist/syncsenta_local/models/

# Copy documentation
cp README.md SETUP_GUIDE.md dist/syncsenta_local/

# Package
cd dist
tar -czf syncsenta_local_v0.1.0.tar.gz syncsenta_local/
```

### Share the Package

1. Send `syncsenta_local_v0.1.0.tar.gz` to users
2. They extract it: `tar -xzf syncsenta_local_v0.1.0.tar.gz`
3. They run: `cd syncsenta_local && ./syncsenta_local`

**Note**: Users still need Rust installed unless you use static linking.

---

## System Requirements

### Minimum

- **OS**: Linux, macOS, or Windows 10+
- **RAM**: 4 GB
- **Storage**: 5 GB (2 GB model + 3 GB build artifacts)
- **CPU**: Dual-core processor

### Recommended

- **OS**: Ubuntu 22.04 LTS / macOS 12+ / Windows 11
- **RAM**: 8 GB
- **Storage**: 10 GB
- **CPU**: Quad-core processor (Intel i5 / AMD Ryzen 5 or better)

---

## Next Steps

Once everything is working:

1. **Customize Settings**
   - Adjust temperature, top-p, and max tokens in the sidebar
   - Find the balance between speed and quality

2. **Test with Real Queries**
   - Try KCSE-level questions
   - Test Swahili language support
   - Verify CBC curriculum coverage

3. **Backup Your Data**
   - Chat history is in `data/chat_history/`
   - Copy this folder to backup conversations

4. **Explore Advanced Features**
   - See README.md for encryption setup
   - Check llm_agent_directive.md for technical details

---

## Getting Help

### Documentation
- **README.md**: Full project documentation
- **llm_agent_directive.md**: Technical specifications
- **Cargo.toml**: Dependency versions

### Common Resources
- Rust: https://doc.rust-lang.org/
- Dioxus: https://dioxuslabs.com/
- llm crate: https://github.com/rustformers/llm

### Logs
Check terminal output for detailed error messages:
```bash
RUST_LOG=info cargo run 2>&1 | tee app.log
```

---

**You're all set! Enjoy using SyncSenta Local for offline Kenyan education assistance.**

*Built with ❤️ for students and educators*
