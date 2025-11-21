/// SyncSenta Local - Kenyan Education Assistant
/// 
/// A fully offline LLM desktop application for KCSE, KCPE, and CBC curricula.
/// Built with Rust, Dioxus, GGUF inference, and sled persistence.

#![allow(non_snake_case)]

mod inference;
mod storage;

use dioxus::prelude::*;
use inference::{InferenceEngine, InferenceToken};
use storage::{ChatMessage, ChatStorage, MessageRole};
use std::sync::Arc;
use tokio::sync::Mutex;

/// Application state shared across components
#[derive(Clone)]
struct AppState {
    engine: Arc<Mutex<Option<InferenceEngine>>>,
    storage: Arc<Mutex<ChatStorage>>,
}

/// Inference settings
#[derive(Clone, PartialEq)]
struct InferenceSettings {
    temperature: f32,
    top_p: f32,
    max_tokens: usize,
}

impl Default for InferenceSettings {
    fn default() -> Self {
        Self {
            temperature: 0.7,
            top_p: 0.9,
            max_tokens: 512,
        }
    }
}

fn main() {
    // Initialize logging
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    log::info!("Starting SyncSenta Local - Kenyan Education Assistant");

    // Launch Dioxus desktop application
    dioxus_desktop::launch_cfg(
        App,
        dioxus_desktop::Config::new()
            .with_window(
                dioxus_desktop::WindowBuilder::new()
                    .with_title("SyncSenta Local - Kenyan Education Assistant")
                    .with_inner_size(dioxus_desktop::wry::application::dpi::LogicalSize::new(
                        1200.0, 800.0,
                    ))
                    .with_resizable(true),
            ),
    );
}

/// Main application component
fn App(cx: Scope) -> Element {
    // Initialize storage
    let storage = use_ref(cx, || {
        ChatStorage::new(None).expect("Failed to initialize storage")
    });

    // Initialize state
    let app_state = use_ref(cx, || AppState {
        engine: Arc::new(Mutex::new(None)),
        storage: Arc::new(Mutex::new(storage.read().clone())),
    });

    // Messages state
    let messages = use_state(cx, || Vec::<ChatMessage>::new());
    
    // Input state
    let input_text = use_state(cx, || String::new());
    
    // Loading state
    let is_loading = use_state(cx, || false);
    let is_model_loaded = use_state(cx, || false);
    
    // Settings state
    let settings = use_state(cx, InferenceSettings::default);
    let show_settings = use_state(cx, || false);
    
    // Current assistant response (streaming)
    let current_response = use_state(cx, || String::new());

    // Load messages on startup
    use_effect(cx, (), |_| {
        let storage = storage.clone();
        let messages = messages.clone();
        
        async move {
            if let Ok(loaded_messages) = storage.read().load_messages() {
                messages.set(loaded_messages);
            }
        }
    });

    // Load model on startup
    use_effect(cx, (), |_| {
        let app_state = app_state.clone();
        let is_model_loaded = is_model_loaded.clone();
        
        async move {
            log::info!("Loading GGUF model...");
            
            match InferenceEngine::load_model("gemma-2b-it.gguf") {
                Ok(engine) => {
                    let mut engine_lock = app_state.read().engine.lock().await;
                    *engine_lock = Some(engine);
                    is_model_loaded.set(true);
                    log::info!("Model loaded successfully");
                }
                Err(e) => {
                    log::error!("Failed to load model: {}", e);
                    // Continue without model - show error in UI
                }
            }
        }
    });

    // Handle send message
    let handle_send = move |_| {
        let input = input_text.get().trim().to_string();
        
        if input.is_empty() || *is_loading.get() {
            return;
        }

        let app_state = app_state.clone();
        let storage = storage.clone();
        let messages = messages.clone();
        let current_response = current_response.clone();
        let is_loading = is_loading.clone();
        let settings = settings.get().clone();
        
        // Clear input
        input_text.set(String::new());
        
        // Set loading state
        is_loading.set(true);
        current_response.set(String::new());

        cx.spawn(async move {
            // Save user message
            if let Ok(user_msg) = storage.read().save_message(MessageRole::User, input.clone()) {
                let mut msgs = messages.get().clone();
                msgs.push(user_msg);
                messages.set(msgs);
            }

            // Get conversation history
            let history = storage.read().get_conversation_history().unwrap_or_default();

            // Run inference
            let engine_lock = app_state.read().engine.lock().await;
            
            if let Some(engine) = engine_lock.as_ref() {
                let mut rx = engine.run_inference_streaming(
                    input,
                    history,
                    settings.temperature,
                    settings.top_p,
                    settings.max_tokens,
                ).await;

                // Drop lock to allow other operations
                drop(engine_lock);

                let mut full_response = String::new();

                // Receive tokens
                while let Some(token) = rx.recv().await {
                    match token {
                        InferenceToken::Token(t) => {
                            full_response.push_str(&t);
                            current_response.set(full_response.clone());
                        }
                        InferenceToken::Done => {
                            break;
                        }
                        InferenceToken::Error(e) => {
                            log::error!("Inference error: {}", e);
                            full_response = format!("Error: {}", e);
                            current_response.set(full_response.clone());
                            break;
                        }
                    }
                }

                // Save assistant response
                if !full_response.is_empty() {
                    if let Ok(assistant_msg) = storage.read().save_message(
                        MessageRole::Assistant,
                        full_response.clone(),
                    ) {
                        let mut msgs = messages.get().clone();
                        msgs.push(assistant_msg);
                        messages.set(msgs);
                    }
                }

                current_response.set(String::new());
            } else {
                log::error!("Model not loaded");
            }

            is_loading.set(false);
        });
    };

    // Render UI
    cx.render(rsx! {
        style { include_str!("../styles.css") }
        
        div {
            class: "app-container",
            
            // Sidebar
            div {
                class: "sidebar",
                
                div {
                    class: "sidebar-header",
                    h2 { "SyncSenta Local" }
                    p { class: "subtitle", "Kenyan Education Assistant" }
                }
                
                div {
                    class: "sidebar-content",
                    
                    div {
                        class: "status-section",
                        h3 { "Status" }
                        
                        div {
                            class: "status-item",
                            span { class: "status-label", "Model:" }
                            span {
                                class: if *is_model_loaded.get() { "status-value success" } else { "status-value error" },
                                if *is_model_loaded.get() { "Loaded ✓" } else { "Not Loaded ✗" }
                            }
                        }
                        
                        div {
                            class: "status-item",
                            span { class: "status-label", "Messages:" }
                            span { class: "status-value", "{messages.get().len()}" }
                        }
                    }
                    
                    div {
                        class: "settings-section",
                        
                        button {
                            class: "settings-toggle",
                            onclick: move |_| show_settings.set(!show_settings.get()),
                            if *show_settings.get() { "Hide Settings ▲" } else { "Show Settings ▼" }
                        }
                        
                        if *show_settings.get() {
                            rsx! {
                                div {
                                    class: "settings-panel",
                                    
                                    div {
                                        class: "setting-item",
                                        label { "Temperature: {settings.get().temperature:.2}" }
                                        input {
                                            r#type: "range",
                                            min: "0.0",
                                            max: "2.0",
                                            step: "0.1",
                                            value: "{settings.get().temperature}",
                                            oninput: move |evt| {
                                                if let Ok(val) = evt.value.parse::<f32>() {
                                                    let mut s = settings.get().clone();
                                                    s.temperature = val;
                                                    settings.set(s);
                                                }
                                            }
                                        }
                                    }
                                    
                                    div {
                                        class: "setting-item",
                                        label { "Top P: {settings.get().top_p:.2}" }
                                        input {
                                            r#type: "range",
                                            min: "0.0",
                                            max: "1.0",
                                            step: "0.05",
                                            value: "{settings.get().top_p}",
                                            oninput: move |evt| {
                                                if let Ok(val) = evt.value.parse::<f32>() {
                                                    let mut s = settings.get().clone();
                                                    s.top_p = val;
                                                    settings.set(s);
                                                }
                                            }
                                        }
                                    }
                                    
                                    div {
                                        class: "setting-item",
                                        label { "Max Tokens: {settings.get().max_tokens}" }
                                        input {
                                            r#type: "range",
                                            min: "128",
                                            max: "2048",
                                            step: "128",
                                            value: "{settings.get().max_tokens}",
                                            oninput: move |evt| {
                                                if let Ok(val) = evt.value.parse::<usize>() {
                                                    let mut s = settings.get().clone();
                                                    s.max_tokens = val;
                                                    settings.set(s);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    
                    div {
                        class: "info-section",
                        h3 { "About" }
                        p { "Offline LLM for KCSE, KCPE, and CBC curricula" }
                        p { class: "small-text", "Supports English, Swahili, and Sheng" }
                    }
                }
            }
            
            // Main chat area
            div {
                class: "chat-container",
                
                // Messages
                div {
                    class: "messages-area",
                    id: "messages-scroll",
                    
                    if messages.get().is_empty() && current_response.get().is_empty() {
                        rsx! {
                            div {
                                class: "welcome-message",
                                h1 { "Welcome to SyncSenta Local" }
                                p { "Your offline Kenyan education assistant for KCSE, KCPE, and CBC curricula." }
                                p { "Ask questions in English, Swahili, or Sheng!" }
                            }
                        }
                    }
                    
                    for msg in messages.get().iter() {
                        rsx! {
                            div {
                                class: if msg.role == MessageRole::User { "message user-message" } else { "message assistant-message" },
                                
                                div {
                                    class: "message-header",
                                    span {
                                        class: "message-role",
                                        if msg.role == MessageRole::User { "You" } else { "SyncSenta" }
                                    }
                                    span {
                                        class: "message-time",
                                        "{msg.timestamp.format(\"%H:%M\")}"
                                    }
                                }
                                
                                div {
                                    class: "message-content",
                                    "{msg.content}"
                                }
                            }
                        }
                    }
                    
                    // Current streaming response
                    if !current_response.get().is_empty() {
                        rsx! {
                            div {
                                class: "message assistant-message streaming",
                                
                                div {
                                    class: "message-header",
                                    span { class: "message-role", "SyncSenta" }
                                    span { class: "message-time", "typing..." }
                                }
                                
                                div {
                                    class: "message-content",
                                    "{current_response.get()}"
                                    span { class: "cursor", "▊" }
                                }
                            }
                        }
                    }
                }
                
                // Input area
                div {
                    class: "input-area",
                    
                    input {
                        class: "message-input",
                        r#type: "text",
                        placeholder: "Ask a question about KCSE, KCPE, or CBC...",
                        value: "{input_text.get()}",
                        disabled: *is_loading.get() || !*is_model_loaded.get(),
                        oninput: move |evt| input_text.set(evt.value.clone()),
                        onkeypress: move |evt| {
                            if evt.key() == Key::Enter {
                                handle_send(());
                            }
                        }
                    }
                    
                    button {
                        class: "send-button",
                        disabled: *is_loading.get() || !*is_model_loaded.get() || input_text.get().trim().is_empty(),
                        onclick: handle_send,
                        if *is_loading.get() { "⏳" } else { "Send ➤" }
                    }
                }
            }
        }
    })
}
