/// SyncSenta Local - Inference Engine
/// 
/// This module handles GGUF model loading and asynchronous streaming inference
/// using the llm crate. Designed for offline operation with Gemma-2B-it models.

use anyhow::{Context, Result};
use llm::models::Llama;
use llm::{InferenceParameters, InferenceSession, InferenceSessionConfig, Model, ModelParameters};
use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::mpsc;

/// Maximum context length for the model (4096 tokens as per spec)
const MAX_CONTEXT_LENGTH: usize = 4096;

/// Token chunk type for streaming inference
#[derive(Debug, Clone)]
pub enum InferenceToken {
    Token(String),
    Done,
    Error(String),
}

/// Inference engine that manages the GGUF model
pub struct InferenceEngine {
    model: Arc<Llama>,
}

impl InferenceEngine {
    /// Load the GGUF model from the models/ directory
    /// 
    /// # Arguments
    /// * `model_name` - Name of the GGUF file (e.g., "gemma-2b-it.gguf")
    /// 
    /// # Returns
    /// * `Result<Self>` - Initialized inference engine or error
    pub fn load_model(model_name: &str) -> Result<Self> {
        log::info!("Loading GGUF model: {}", model_name);

        // Construct path relative to executable (for offline operation)
        let exe_path = std::env::current_exe()
            .context("Failed to get executable path")?;
        let exe_dir = exe_path
            .parent()
            .context("Failed to get executable directory")?;
        let model_path = exe_dir.join("models").join(model_name);

        log::info!("Model path: {:?}", model_path);

        // Verify model file exists
        if !model_path.exists() {
            anyhow::bail!(
                "Model file not found: {:?}\nPlease place the GGUF model in the models/ directory",
                model_path
            );
        }

        // Load model with optimized parameters
        let model_params = ModelParameters {
            prefer_mmap: true, // Memory-map for efficiency
            context_size: MAX_CONTEXT_LENGTH,
            lora_adapters: None,
            use_gpu: false, // CPU-only for maximum compatibility
            gpu_layers: None,
            rope_overrides: None,
            n_gqa: None,
        };

        let model = llm::load::<Llama>(
            &model_path,
            llm::TokenizerSource::Embedded,
            model_params,
            llm::load_progress_callback_stdout,
        )
        .context("Failed to load GGUF model")?;

        log::info!("Model loaded successfully");

        Ok(Self {
            model: Arc::new(model),
        })
    }

    /// Format prompt using Gemma instruction-tuning format
    /// 
    /// # Arguments
    /// * `user_message` - The user's input message
    /// * `conversation_history` - Previous messages for context
    /// 
    /// # Returns
    /// * Formatted prompt string
    fn format_gemma_prompt(
        user_message: &str,
        conversation_history: &[(String, String)],
    ) -> String {
        let mut prompt = String::new();

        // Add conversation history
        for (user_msg, assistant_msg) in conversation_history {
            prompt.push_str(&format!(
                "<start_of_turn>user\n{}\n<end_of_turn>\n<start_of_turn>model\n{}\n<end_of_turn>\n",
                user_msg, assistant_msg
            ));
        }

        // Add current user message
        prompt.push_str(&format!(
            "<start_of_turn>user\n{}\n<end_of_turn>\n<start_of_turn>model\n",
            user_message
        ));

        prompt
    }

    /// Run streaming inference asynchronously
    /// 
    /// # Arguments
    /// * `user_message` - The user's input message
    /// * `conversation_history` - Previous conversation turns
    /// * `temperature` - Sampling temperature (0.0-2.0)
    /// * `top_p` - Nucleus sampling parameter
    /// * `max_tokens` - Maximum tokens to generate
    /// 
    /// # Returns
    /// * `mpsc::Receiver<InferenceToken>` - Channel for receiving tokens
    pub async fn run_inference_streaming(
        &self,
        user_message: String,
        conversation_history: Vec<(String, String)>,
        temperature: f32,
        top_p: f32,
        max_tokens: usize,
    ) -> mpsc::Receiver<InferenceToken> {
        let (tx, rx) = mpsc::channel::<InferenceToken>(100);
        let model = Arc::clone(&self.model);

        // Spawn inference task on blocking thread pool
        tokio::task::spawn_blocking(move || {
            let result = Self::inference_blocking(
                &model,
                &user_message,
                &conversation_history,
                temperature,
                top_p,
                max_tokens,
                tx.clone(),
            );

            if let Err(e) = result {
                let _ = tx.blocking_send(InferenceToken::Error(e.to_string()));
            }
            let _ = tx.blocking_send(InferenceToken::Done);
        });

        rx
    }

    /// Blocking inference implementation
    fn inference_blocking(
        model: &Llama,
        user_message: &str,
        conversation_history: &[(String, String)],
        temperature: f32,
        top_p: f32,
        max_tokens: usize,
        tx: mpsc::Sender<InferenceToken>,
    ) -> Result<()> {
        // Format prompt with Gemma instruction format
        let prompt = Self::format_gemma_prompt(user_message, conversation_history);

        log::debug!("Formatted prompt:\n{}", prompt);

        // Configure inference parameters
        let inference_params = InferenceParameters {
            sampler: Arc::new(llm::samplers::TopPTopK {
                temperature,
                top_p: top_p as f64,
                top_k: 40,
                repeat_penalty: 1.1,
                repetition_penalty_last_n: 64,
                bias_tokens: Default::default(),
                penalty_last_n: 64,
            }),
        };

        // Create inference session
        let mut session = model.start_session(InferenceSessionConfig {
            memory_k: Default::default(),
            memory_v: Default::default(),
        });

        // Run inference with streaming callback
        let mut token_count = 0;
        session.infer::<Infallible>(
            model,
            &mut rand::thread_rng(),
            &llm::InferenceRequest {
                prompt: llm::Prompt::Text(&prompt),
                parameters: &inference_params,
                play_back_previous_tokens: false,
                maximum_token_count: Some(max_tokens),
            },
            &mut Default::default(),
            |response| {
                match response {
                    llm::InferenceResponse::PromptToken(_) => {
                        // Ignore prompt tokens
                    }
                    llm::InferenceResponse::InferredToken(token) => {
                        token_count += 1;
                        
                        // Send token through channel
                        if tx.blocking_send(InferenceToken::Token(token.clone())).is_err() {
                            log::warn!("Receiver dropped, stopping inference");
                            return Ok(llm::InferenceFeedback::Halt);
                        }

                        // Check max tokens
                        if token_count >= max_tokens {
                            return Ok(llm::InferenceFeedback::Halt);
                        }
                    }
                    llm::InferenceResponse::EotToken => {
                        log::debug!("End of text token received");
                        return Ok(llm::InferenceFeedback::Halt);
                    }
                    _ => {}
                }

                Ok(llm::InferenceFeedback::Continue)
            },
        )
        .context("Inference failed")?;

        log::info!("Inference completed: {} tokens generated", token_count);

        Ok(())
    }
}
