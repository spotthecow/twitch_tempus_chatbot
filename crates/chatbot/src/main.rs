#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv()?;

    let client = reqwest::Client::new();

    let auth_request = TwitchClientCredentialsRequest::from_env()?;

    let app_token: TwitchClientCredentialsResponse = client
        .post("https://id.twitch.tv/oauth2/token")
        .form(&auth_request)
        .send()
        .await?
        .json()
        .await?;

    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        "Authorization",
        format!("Bearer {}", app_token.access_token).parse()?,
    );
    headers.insert("Client-ID", std::env::var("twitch_client_id")?.parse()?);
    let client = reqwest::Client::builder()
        .default_headers(headers)
        .build()?;

    let message_request = SendChatMessageRequest::new(
        String::from("1141001991"),
        String::from("1141001991"),
        String::from("This is a test!@!!!!!!"),
    );

    client
        .post("https://api.twitch.tv/helix/chat/messages")
        .json(&message_request)
        .send()
        .await?;

    // let user = client
    //     .get("https://api.twitch.tv/helix/users?login=spot_the_cow")
    //     .send()
    //     .await?
    //     .text()
    //     .await?;

    // dbg!(user);

    Ok(())
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TwitchClientCredentialsRequest {
    pub client_id: String,
    pub client_secret: String,
    pub grant_type: String,
}

impl TwitchClientCredentialsRequest {
    /// Creates the request using environment variables `twitch_client_id` and `twitch_client_secret`.
    /// Returns an error if the variables are not set.
    pub fn from_env() -> anyhow::Result<Self> {
        let client_id = std::env::var("twitch_client_id")?;
        let client_secret = std::env::var("twitch_client_secret")?;

        Ok(Self {
            client_id,
            client_secret,
            grant_type: String::from("client_credentials"),
        })
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct TwitchClientCredentialsResponse {
    pub access_token: String,
    pub expires_in: u32,
    pub token_type: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TwitchAuthCodeRequest {
    pub client_id: String,
    pub force_verify: Option<bool>,
    pub redirect_uri: String, // Twitch docs specify type `URI`, not just `String`
    pub response_type: String, // must be set to `code`
    pub scope: String,        // space delimited url encoded
    pub state: Option<String>,
}

impl TwitchAuthCodeRequest {
    fn new_for_chatbot_from_env() -> anyhow::Result<Self> {
        let client_id = std::env::var("twitch_client_id")?;
        let scope = "user:read:chat user:write:chat user:bot";
        let scope_url_encoded = scope.replace(":", "%3A");

        Ok(Self {
            client_id,
            force_verify: Some(true),
            redirect_uri: String::from("https://localhost"),
            response_type: String::from("code"),
            scope: scope_url_encoded,
            state: None,
        })
    }

    fn to_uri(&self) -> anyhow::Result<String> {
        let params = serde_qs::to_string(&self)?;
        Ok(format!("https://id.twitch.tv/oauth2/authorize?{params}"))
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(untagged)]
pub enum TwitchAuthCodeResponse {
    Success {
        code: String,
        scope: String,
        state: String,
    },
    Error {
        error: String,
        error_description: String,
        state: String,
    },
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SendChatMessageRequest {
    pub broadcaster_id: String,
    pub sender_id: String,
    pub message: String,
    pub reply_parent_message_id: Option<String>,
    pub for_source_only: Option<bool>,
}

impl SendChatMessageRequest {
    pub fn new(broadcaster_id: String, sender_id: String, message: String) -> Self {
        Self {
            broadcaster_id,
            sender_id,
            message,
            reply_parent_message_id: None,
            for_source_only: None,
        }
    }
}
