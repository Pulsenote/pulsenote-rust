//! Ergonomic entry point for the Pulsenote email API.
//!
//! [`Pulsenote`] is a thin wrapper over the generated data-plane client: it
//! holds a [`Configuration`], wires up the `X-API-Key` header and the
//! `https://api.pulsenote.eu` base URL, and exposes the send operation
//! directly. Every other generated operation stays reachable through
//! [`Pulsenote::configuration`].

use crate::apis::configuration::{ApiKey, Configuration};
use crate::apis::{notifications_api, Error};
use crate::models::{SendEmailDto, SendEmailResponseDto};

/// Default Pulsenote API host.
pub const DEFAULT_BASE_URL: &str = "https://api.pulsenote.eu";

/// A configured Pulsenote client.
///
/// ```no_run
/// use pulsenote::{Pulsenote, SendEmailDto};
///
/// # async fn run() -> Result<(), Box<dyn std::error::Error>> {
/// let client = Pulsenote::from_env()?;
///
/// let mut msg = SendEmailDto::new("greg@example.com".to_string());
/// msg.from = Some("noreply@acme.com".to_string());
/// msg.subject = Some("Welcome".to_string());
/// msg.html = Some("<h1>Hi</h1>".to_string());
///
/// let sent = client.send(msg).await?;
/// println!("{} {:?}", sent.id, sent.status);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct Pulsenote {
    configuration: Configuration,
}

impl Pulsenote {
    /// Create a client from an API key, pointed at the default API host.
    ///
    /// Find your key in the Pulsenote dashboard under Settings → API Keys.
    pub fn new(api_key: impl Into<String>) -> Self {
        let configuration = Configuration {
            base_path: DEFAULT_BASE_URL.to_owned(),
            api_key: Some(ApiKey {
                prefix: None,
                key: api_key.into(),
            }),
            ..Configuration::default()
        };
        Self { configuration }
    }

    /// Create a client from the environment.
    ///
    /// Reads `PULSENOTE_API_KEY` (required) and `PULSENOTE_BASE_URL` (optional,
    /// defaults to [`DEFAULT_BASE_URL`]).
    pub fn from_env() -> Result<Self, FromEnvError> {
        let api_key = std::env::var("PULSENOTE_API_KEY")
            .ok()
            .filter(|key| !key.trim().is_empty())
            .ok_or(FromEnvError::MissingApiKey)?;

        let mut client = Self::new(api_key);

        if let Some(base_url) = std::env::var("PULSENOTE_BASE_URL")
            .ok()
            .filter(|url| !url.trim().is_empty())
        {
            client.configuration.base_path = base_url;
        }

        Ok(client)
    }

    /// Queue an email for delivery.
    ///
    /// Note that a send is accepted (and this returns `Ok`) before it is
    /// delivered. Until you verify a sending domain the response comes back
    /// with `status: SANDBOX` and `sandbox: Some(true)` — rendered and stored
    /// for preview, but never delivered. See the crate README.
    pub async fn send(
        &self,
        msg: SendEmailDto,
    ) -> Result<SendEmailResponseDto, Error<notifications_api::SendNotificationError>> {
        notifications_api::send_notification(&self.configuration, msg).await
    }

    /// Borrow the underlying generated [`Configuration`].
    ///
    /// Pass this to any generated API module to reach an operation the wrapper
    /// does not expose directly, e.g.
    /// `pulsenote::apis::domains_api::list_domains(client.configuration()).await`.
    pub fn configuration(&self) -> &Configuration {
        &self.configuration
    }

    /// Mutably borrow the underlying [`Configuration`] to tune the HTTP client,
    /// user agent or base URL.
    pub fn configuration_mut(&mut self) -> &mut Configuration {
        &mut self.configuration
    }
}

/// Error returned by [`Pulsenote::from_env`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FromEnvError {
    /// `PULSENOTE_API_KEY` is unset or empty.
    MissingApiKey,
}

impl std::fmt::Display for FromEnvError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FromEnvError::MissingApiKey => {
                write!(f, "PULSENOTE_API_KEY is not set")
            }
        }
    }
}

impl std::error::Error for FromEnvError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_sets_base_url_and_api_key() {
        let client = Pulsenote::new("pk_test_123");
        assert_eq!(client.configuration().base_path, DEFAULT_BASE_URL);
        let api_key = client
            .configuration()
            .api_key
            .as_ref()
            .expect("api key is set");
        assert_eq!(api_key.key, "pk_test_123");
        assert!(api_key.prefix.is_none());
    }

    #[test]
    fn configuration_mut_allows_overriding_base_url() {
        let mut client = Pulsenote::new("pk_test_123");
        client.configuration_mut().base_path = "https://example.test".to_owned();
        assert_eq!(client.configuration().base_path, "https://example.test");
    }

    #[test]
    fn from_env_error_displays() {
        assert_eq!(
            FromEnvError::MissingApiKey.to_string(),
            "PULSENOTE_API_KEY is not set"
        );
    }

    // Kept in a single test so the process-global environment is mutated from
    // one place only, avoiding races with other (parallel) tests.
    #[test]
    fn from_env_reads_key_and_optional_base_url() {
        std::env::remove_var("PULSENOTE_API_KEY");
        std::env::remove_var("PULSENOTE_BASE_URL");
        assert_eq!(
            Pulsenote::from_env().unwrap_err(),
            FromEnvError::MissingApiKey
        );

        std::env::set_var("PULSENOTE_API_KEY", "pk_env_key");
        let client = Pulsenote::from_env().expect("key present");
        assert_eq!(client.configuration().base_path, DEFAULT_BASE_URL);
        assert_eq!(
            client.configuration().api_key.as_ref().unwrap().key,
            "pk_env_key"
        );

        std::env::set_var("PULSENOTE_BASE_URL", "https://staging.pulsenote.eu");
        let client = Pulsenote::from_env().expect("key present");
        assert_eq!(
            client.configuration().base_path,
            "https://staging.pulsenote.eu"
        );

        std::env::remove_var("PULSENOTE_API_KEY");
        std::env::remove_var("PULSENOTE_BASE_URL");
    }
}
