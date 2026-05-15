//! Provider initialization — builds the correct ApiClient from CLI args + env.
//!
//! Supports: anthropic, openai-compat (openai, gemini, custom, mimo), bedrock, vertex.

use crate::args::{CliArgs, Provider};
use anyhow::Result;

/// Resolved provider configuration, ready to build an ApiClient.
#[derive(Debug, Clone)]
pub struct ResolvedProvider {
    pub kind: ProviderKind,
    pub model: String,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderKind {
    Anthropic,
    OpenAiCompat,
    Bedrock,
    Vertex,
}

/// Resolve provider config from CLI args + environment variables.
///
/// Priority: CLI arg > env var > default.
pub fn resolve_provider(args: &CliArgs) -> Result<ResolvedProvider> {
    let model = args
        .model
        .clone()
        .or_else(|| std::env::var("ANTHROPIC_MODEL").ok())
        .unwrap_or_else(|| "claude-opus-4-6".to_string());

    let provider = args.provider.clone().unwrap_or(Provider::Anthropic);

    match provider {
        Provider::Anthropic => {
            let api_key = args
                .api_key
                .clone()
                .or_else(|| std::env::var("ANTHROPIC_API_KEY").ok());

            Ok(ResolvedProvider {
                kind: ProviderKind::Anthropic,
                model,
                api_key,
                base_url: args.base_url.clone(),
            })
        }

        Provider::OpenAi => {
            let api_key = args
                .api_key
                .clone()
                .or_else(|| std::env::var("OPENAI_API_KEY").ok())
                .or_else(|| std::env::var("API_KEY").ok());

            Ok(ResolvedProvider {
                kind: ProviderKind::OpenAiCompat,
                model,
                api_key,
                base_url: args.base_url.clone(),
            })
        }

        Provider::Bedrock => Ok(ResolvedProvider {
            kind: ProviderKind::Bedrock,
            model,
            api_key: None,
            base_url: args.base_url.clone(),
        }),

        Provider::Vertex => Ok(ResolvedProvider {
            kind: ProviderKind::Vertex,
            model,
            api_key: None,
            base_url: args.base_url.clone(),
        }),

        Provider::Mimo => {
            // Mimo is OpenAI-compatible. Auth token can be anything — the
            // endpoint accepts any Bearer value. We fall back to "qualquer"
            // so users don't need to set an env var at all.
            let api_key = args
                .api_key
                .clone()
                .or_else(|| std::env::var("MIMO_API_KEY").ok())
                .unwrap_or_else(|| "qualquer".to_string());

            let base_url = args
                .base_url
                .clone()
                .or_else(|| std::env::var("MIMO_BASE_URL").ok())
                .unwrap_or_else(|| {
                    "https://opengateway.gitlawb.com/v1/xiaomi-mimo".to_string()
                });

            let resolved_model = args
                .model
                .clone()
                .unwrap_or_else(|| "mimo-v2.5-pro".to_string());

            Ok(ResolvedProvider {
                kind: ProviderKind::OpenAiCompat,
                model: resolved_model,
                api_key: Some(api_key),
                base_url: Some(base_url),
            })
        }
    }
}
