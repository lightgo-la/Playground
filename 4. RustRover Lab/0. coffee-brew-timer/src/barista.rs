//! Sends the taste you want, or notes on the last cup, and gets an adjusted recipe back.

use crate::recipe::{Grind, Pour, Recipe};
use anthropic::error::RequestError;
use anthropic::types::beta::messages::{
    BetaEffortLevel, BetaFallbacksParam, BetaMessageParam, BetaOutputConfig, MessageCreateParams,
};
use anthropic::{ApiErrorKind, CallError, Client};
use std::time::Duration;

const MODEL: &str = "claude-opus-5-6";
const MAX_TOKENS: i64 = 16_000;
const TIMEOUT: Duration = Duration::from_secs(90);

const SYSTEM: &str = "\
You are a barista who writes pour-over recipes. Read the current recipe and what the customer says \
(beans, servings, taste, how the last cup was), then adjust the recipe.
- Leave alone anything the customer's words don't affect.
- total_percent is the cumulative water when that pour ends. It rises with every pour and the last one is 100.
- If a request is out of range, use the closest value and say so in reason.
- In reason, say what you changed and why. Write it in English even if the customer uses another language, \
in at most two sentences and about 140 characters.
- If the message isn't about coffee, return the recipe unchanged and say so in reason.";

#[derive(Debug, Clone)]
pub struct Suggestion {
    pub recipe: Recipe,
    pub reason: String,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct Reply {
    #[schemars(range(min = 10, max = 40))]
    coffee_grams: u32,
    /// Total water per gram of coffee, in ml
    #[schemars(range(min = 12.0, max = 18.0))]
    water_ratio: f32,
    #[schemars(range(min = 80, max = 100))]
    water_celsius: u32,
    grind: Grind,
    /// Bloom water per gram of coffee, in ml
    #[schemars(range(min = 1.5, max = 3.0))]
    bloom_water_per_gram: f32,
    #[schemars(range(min = 20, max = 60))]
    bloom_seconds: u32,
    /// The 1 to 4 pours after the bloom
    #[schemars(length(min = 1, max = 4))]
    pours: Vec<ReplyPour>,
    reason: String,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct ReplyPour {
    /// Cumulative water, as a percentage of the total
    #[schemars(range(min = 30, max = 100))]
    total_percent: u32,
    #[schemars(range(min = 10, max = 120))]
    seconds: u32,
}

impl Reply {
    fn into_suggestion(self) -> Option<Suggestion> {
        let recipe = Recipe {
            grams: self.coffee_grams as f32,
            // Snap to the slider's steps
            ratio: (self.water_ratio * 2.0).round() / 2.0,
            celsius: self.water_celsius,
            grind: self.grind,
            bloom_ratio: self.bloom_water_per_gram,
            bloom_secs: self.bloom_seconds as f32,
            pours: self
                .pours
                .iter()
                .map(|pour| Pour {
                    share: pour.total_percent as f32 / 100.0,
                    secs: pour.seconds as f32,
                })
                .collect(),
        };
        recipe.is_brewable().then_some(Suggestion {
            recipe,
            reason: self.reason,
        })
    }
}

pub async fn suggest(
    client: Client,
    current: Recipe,
    request: String,
) -> Result<Suggestion, String> {
    let message = format!(
        "Current recipe\n{}\n\nCustomer\n{request}",
        describe(&current)
    );
    let params = MessageCreateParams::new(MODEL, [BetaMessageParam::user(message)], MAX_TOKENS)
        .system(SYSTEM)
        .output_config(BetaOutputConfig::new().effort(BetaEffortLevel::Medium))
        // If this model declines, the API lets another one answer
        .add_beta("server-side-fallback-2026-07-01")
        .fallbacks(BetaFallbacksParam::Default);

    let reply = client
        .beta()
        .messages()
        .parse::<Reply>(params)
        .timeout(TIMEOUT)
        .max_retries(1)
        .await
        .map_err(|error| explain(&error))?;

    reply
        .parsed_output
        .ok()
        .and_then(Reply::into_suggestion)
        .ok_or_else(|| "The suggested recipe wasn't usable. Please ask again.".to_string())
}

fn describe(recipe: &Recipe) -> String {
    let mut lines = vec![format!(
        "Coffee {:.0} g, ratio 1:{:.1}, {:.0} ml in total, water {}°C, grind {}",
        recipe.grams,
        recipe.ratio,
        recipe.total_ml(),
        recipe.celsius,
        recipe.grind.label(),
    )];
    for step in recipe.steps() {
        lines.push(format!(
            "{}: {:.0} s, up to {:.0} ml ({:.0}%)",
            step.name,
            step.end - step.start,
            step.target_ml,
            step.target_ml / recipe.total_ml() * 100.0,
        ));
    }
    lines.join("\n")
}

fn explain(error: &CallError) -> String {
    match error {
        CallError::Request(RequestError::MissingCredentials { .. }) => {
            "No API key found. Set ANTHROPIC_API_KEY and restart the app."
        }
        CallError::Request(RequestError::Credentials(_)) => {
            "Your sign-in has expired. Sign in again and restart the app."
        }
        CallError::Api(api) => match api.kind() {
            ApiErrorKind::Authentication | ApiErrorKind::PermissionDenied => {
                "The API key was rejected. Check ANTHROPIC_API_KEY."
            }
            ApiErrorKind::PaymentRequired => "Not enough API credits.",
            ApiErrorKind::RateLimit => "Too many requests. Try again in a moment.",
            _ if api.is_retryable() => "The server is busy. Try again in a moment.",
            _ => return format!("The request was rejected ({}).", api.status()),
        },
        CallError::Timeout(_) => "No answer in time. Please try again.",
        CallError::Connection(_) => "Check your internet connection.",
        _ => "Couldn't get a suggestion. Please try again.",
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use anthropic::transport::mock::MockHttpClient;
    use anthropic::types::beta::messages::BetaMessage;

    const REPLY: &str = r#"{
        "coffee_grams": 30, "water_ratio": 16.2, "water_celsius": 94, "grind": "medium-fine",
        "bloom_water_per_gram": 2.5, "bloom_seconds": 40,
        "pours": [
            {"total_percent": 50, "seconds": 40},
            {"total_percent": 75, "seconds": 35},
            {"total_percent": 100, "seconds": 35}
        ],
        "reason": "Scaled up for two cups."
    }"#;

    async fn ask(api: &MockHttpClient) -> Result<Suggestion, String> {
        suggest(api.client(), Recipe::default(), "bright, two cups".into()).await
    }

    #[tokio::test]
    async fn reply_becomes_a_recipe() {
        let api = MockHttpClient::new();
        api.push_message(BetaMessage::mock(REPLY));

        let suggestion = ask(&api).await.unwrap();
        assert_eq!(suggestion.recipe.ratio, 16.0);
        assert_eq!(suggestion.recipe.total_ml(), 480.0);
        assert_eq!(suggestion.recipe.grind, Grind::MediumFine);
        let targets: Vec<_> = suggestion
            .recipe
            .steps()
            .iter()
            .map(|s| s.target_ml)
            .collect();
        assert_eq!(targets, [75.0, 240.0, 360.0, 480.0]);
        assert_eq!(suggestion.recipe.duration(), Duration::from_secs(150));

        let sent = api.last_request().json();
        assert_eq!(sent["model"], MODEL);
        let text = sent["messages"][0]["content"].to_string();
        assert!(text.contains("bright, two cups") && text.contains("up to 180 ml (60%)"));
        assert_eq!(sent["output_config"]["format"]["type"], "json_schema");
        assert_eq!(sent["output_config"]["effort"], "medium");
    }

    #[tokio::test]
    async fn unusable_replies_are_refused() {
        for (from, to) in [
            (r#""total_percent": 100"#, r#""total_percent": 90"#),
            (r#""total_percent": 75"#, r#""total_percent": 50"#),
            (r#""coffee_grams": 30"#, r#""coffee_grams": 300"#),
            (r#""water_ratio": 16.2"#, r#""water_ratio": 3"#),
        ] {
            let api = MockHttpClient::new();
            api.push_message(BetaMessage::mock(REPLY.replace(from, to)));
            assert!(ask(&api).await.is_err(), "{to}");
        }
    }

    #[tokio::test]
    async fn api_errors_are_explained() {
        for (status, expected) in [(401, "API key"), (400, "400")] {
            let api = MockHttpClient::new();
            api.push_json(
                status,
                r#"{"type":"error","error":{"type":"x","message":"secret detail"}}"#,
            );
            let error = ask(&api).await.unwrap_err();
            assert!(error.contains(expected), "{error}");
            assert!(!error.contains("secret detail"));
        }
    }
}
