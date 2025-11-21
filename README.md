# Models Directory

## Purpose

This directory is where you place your **GGUF model files** for SyncSenta Local.

---

## Required Model

**File Name**: `gemma-2b-it.gguf`  
**Format**: GGUF (GPT-Generated Unified Format)  
**Type**: Gemma-2B instruction-tuned model  
**Size**: ~2-4 GB (depending on quantization)

---

## How to Obtain the Model

### Option 1: Download from Provider
Contact your educational institution or model provider for the fine-tuned Gemma-2B-it GGUF file optimized for Kenyan curricula (KCSE, KCPE, CBC).

### Option 2: Convert from HuggingFace
If you have access to a HuggingFace model:

1. Install llama.cpp conversion tools
2. Download the Gemma-2B-it model from HuggingFace
3. Convert to GGUF format using `convert.py`
4. Place the resulting `.gguf` file here

### Option 3: Use a Compatible Model
Any Gemma-2B-it GGUF model will work, though performance for Kenyan education may vary without fine-tuning.

**Compatible Sources**:
- TheBloke on HuggingFace (GGUF versions)
- Official Gemma releases converted to GGUF
- Community fine-tuned models

---

## File Placement

Simply copy your GGUF file into this directory:

```bash
cp /path/to/your/gemma-2b-it.gguf models/
```

**Expected structure**:
```
models/
└── gemma-2b-it.gguf   ← Your model file here
```

---

## Verification

After placing the model, verify it's detected:

```bash
# Check file exists
ls -lh models/gemma-2b-it.gguf

# Check file type (Linux/macOS)
file models/gemma-2b-it.gguf
# Should output: GGUF model file
```

---

## Supported Quantizations

The llm crate supports various GGUF quantizations:

| Quantization | Size | Quality | Speed | RAM Usage |
|--------------|------|---------|-------|-----------|
| **Q4_0** | ~1.5 GB | Good | Fast | 3-4 GB |
| **Q4_1** | ~1.7 GB | Better | Fast | 3-4 GB |
| **Q5_0** | ~2.0 GB | Very Good | Medium | 4-5 GB |
| **Q5_1** | ~2.2 GB | Excellent | Medium | 4-5 GB |
| **Q8_0** | ~3.5 GB | Best | Slow | 6-7 GB |

**Recommendation**: Use **Q4_1** or **Q5_0** for the best balance of quality and performance.

---

## Model Requirements

### Format
- **Must be**: GGUF format
- **Not supported**: GGML (old format), PyTorch, SafeTensors

### Architecture
- **Gemma-2B-it** (instruction-tuned variant)
- Other Gemma models may work but are untested

### Fine-Tuning (Optional but Recommended)
For best results with Kenyan education:
- Fine-tuned on KCSE, KCPE, CBC curricula
- Bilingual support (English/Swahili/Sheng)
- Kenyan context and examples

---

## Troubleshooting

### "Model file not found"
- Ensure the file is named exactly `gemma-2b-it.gguf` (case-sensitive)
- Verify it's in the `models/` directory
- Check file permissions (must be readable)

### "Failed to load GGUF model"
- Verify the file is a valid GGUF file (not corrupted)
- Check you have enough RAM (4+ GB free)
- Try a smaller quantization (Q4_0)

### "Incompatible model format"
- Ensure the file is GGUF, not GGML
- Update the llm crate to the latest version
- Re-download the model if corrupted

---

## Custom Model Names

If you want to use a different filename, edit `src/main.rs`:

```rust
match InferenceEngine::load_model("your-custom-name.gguf") {
    // ...
}
```

Then place your model with that name in this directory.

---

## Security Note

**Do not commit large model files to Git!**

The `.gitignore` file excludes `*.gguf` files to prevent accidental commits. Models should be distributed separately due to their size (2-4 GB).

---

## License Compliance

Ensure you have the right to use and distribute the model:

- **Gemma models**: Check Google's Gemma license
- **Fine-tuned models**: Verify the fine-tuner's license
- **Commercial use**: Some models restrict commercial use

---

## Additional Models (Future)

In future versions, SyncSenta Local may support:
- Multiple models (switchable in UI)
- Larger models (7B, 13B)
- Specialized models (math, science, languages)

For now, only one model is loaded at a time.

---

**Once you've placed your model here, run the application and verify "Model: Loaded ✓" appears in the sidebar.**

Happy learning! 📚
