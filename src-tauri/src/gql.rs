//! Cliente GraphQL de Twitch: canje de puntos de canal y consulta de saldo.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use serde::{Deserialize, Serialize};

const GQL_URL: &str = "https://gql.twitch.tv/gql";
const SPADE_URL: &str = "https://spade.twitch.tv/track";
const DEVICE_AUTH_URL: &str = "https://id.twitch.tv/oauth2/device";
const DEVICE_TOKEN_URL: &str = "https://id.twitch.tv/oauth2/token";
const VALIDATE_URL: &str = "https://id.twitch.tv/oauth2/validate";
/// Public Twitch web Client-ID (used for legacy/third-party GQL fallback).
const WEB_CLIENT_ID: &str = "kimne78kx3ncx6brgo4mv6wki5h1ko";
/// First-party Twitch Android TV Client-ID used for Device Code Flow login
/// and real-time PubSub/GQL channel points & drops.
pub const TV_CLIENT_ID: &str = "ue6666qo983tsx6so1t0vnawi233wa";
const USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/125.0.0.0 Safari/537.36";
const TV_USER_AGENT: &str =
    "Dalvik/2.1.0 (Linux; U; Android 7.1.2; SM-G977N Build/LMY48Z) tv.twitch.android.app/16.8.1/1608010";
const CLAIM_POINTS_HASH: &str =
    "46aaeebe02c99afdf4fc97c7c0cba964124bf6b0af229395f1f6d1feed05b3d0";
const CLAIM_DROP_HASH: &str =
    "a455deea71bdc9015b78eb49f4acfbce8baa7ccbedd28e549bb025bd0f751930";

static TX_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Device authorization prompt returned by `POST /oauth2/device`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceFlowPrompt {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub interval: u64,
    pub expires_in: u64,
}

/// Background events emitted while running the Twitch TV Device Code Flow.
#[derive(Clone, Debug)]
pub enum DeviceAuthEvent {
    Code(DeviceFlowPrompt),
    Authorized(String),
    Failed(String),
}

/// Live stream metadata required for the `minute-watched` Spade heartbeat.
#[derive(Clone, Debug)]
pub struct StreamWatchInfo {
    pub channel: String,
    pub channel_id: String,
    pub broadcast_id: String,
    pub game_id: String,
    pub game_name: String,
}

/// Custom channel points reward defined by a broadcaster.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CustomReward {
    pub id: String,
    pub title: String,
    pub prompt: String,
    pub cost: u64,
    pub background_color: String,
    pub is_enabled: bool,
    pub is_paused: bool,
    pub is_in_stock: bool,
    pub is_user_input_required: bool,
    pub cooldown_expires_at: Option<String>,
}

/// Channel points state and available custom rewards for a channel.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ChannelPointsContext {
    pub channel_id: String,
    pub points_name: String,
    pub is_enabled: bool,
    pub balance: Option<u64>,
    pub available_claim_id: Option<String>,
    pub rewards: Vec<CustomReward>,
}

pub struct GqlClient {
    http: reqwest::blocking::Client,
    token: String,
    client_id: String,
    device_id: String,
    first_party: bool,
    spade_url: std::sync::Mutex<Option<String>>,
}

/// Conjunto de emotes de Twitch y el canal que lo posee.
#[derive(Clone, Debug)]
pub struct EmoteSet {
    /// Identificador del conjunto.
    pub id: String,
    /// Login del canal dueño; vacío en los conjuntos globales.
    pub owner: String,
    /// Pares `(id, nombre)`.
    pub emotes: Vec<(String, String)>,
}

impl EmoteSet {
    fn parse(value: &serde_json::Value) -> Self {
        let owner = value
            .pointer("/owner/login")
            .and_then(|login| login.as_str())
            .unwrap_or_default()
            .to_lowercase();
        let emotes = value
            .get("emotes")
            .and_then(|emotes| emotes.as_array())
            .map(|emotes| {
                emotes
                    .iter()
                    .filter_map(|emote| {
                        let id = emote.get("id")?.as_str()?.to_string();
                        let text = emote.get("text")?.as_str()?.to_string();
                        Some((id, text))
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            id: String::new(),
            owner,
            emotes,
        }
    }
}

impl GqlClient {
    pub fn new(token: &str) -> Result<Self, String> {
        Self::build(token, WEB_CLIENT_ID, USER_AGENT, false)
    }

    /// Creates a GQL client configured for a first-party Twitch TV OAuth token
    /// obtained via Device Code Flow (`Authorization: OAuth ...` + TV Client-ID).
    pub fn new_first_party(token: &str) -> Result<Self, String> {
        Self::build(token, TV_CLIENT_ID, TV_USER_AGENT, true)
    }

    fn build(
        token: &str,
        client_id: &str,
        user_agent: &str,
        first_party: bool,
    ) -> Result<Self, String> {
        let http = reqwest::blocking::Client::builder()
            .user_agent(user_agent)
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|err| err.to_string())?;
        let clean = token
            .trim()
            .strip_prefix("oauth:")
            .unwrap_or(token.trim())
            .to_string();
        Ok(Self {
            http,
            token: clean,
            client_id: client_id.to_string(),
            device_id: transaction_id(),
            first_party,
            spade_url: std::sync::Mutex::new(None),
        })
    }

    fn post(&self, payload: serde_json::Value) -> Result<serde_json::Value, String> {
        self.post_with_cookies(payload, false)
    }

    fn post_with_cookies(
        &self,
        payload: serde_json::Value,
        include_auth_cookie: bool,
    ) -> Result<serde_json::Value, String> {
        let auth_header = if self.first_party {
            format!("OAuth {}", self.token)
        } else {
            format!("Bearer {}", self.token)
        };
        let mut req = self
            .http
            .post(GQL_URL)
            .header("Client-ID", &self.client_id)
            .header("Authorization", auth_header)
            .header("Content-Type", "application/json");
        if self.first_party {
            req = req.header("X-Device-Id", &self.device_id);
        }
        if include_auth_cookie && !self.token.is_empty() {
            req = req.header("Cookie", format!("auth-token={}", self.token));
        }
        let response = req.json(&payload).send().map_err(|err| err.to_string())?;
        let status = response.status();
        let text = response.text().map_err(|err| err.to_string())?;
        if !status.is_success() {
            let short: String = text.chars().take(180).collect();
            return Err(format!("GQL respondió {status}: {short}"));
        }
        serde_json::from_str(&text).map_err(|err| err.to_string())
    }

    /// Canjea un cofre de puntos de canal.
    ///
    /// Devuelve el saldo nuevo, o `-1` si Twitch dice que ya estaba reclamado.
    pub fn claim_points(&self, channel_id: &str, claim_id: &str) -> Result<i64, String> {
        if self.first_party {
            let persisted = serde_json::json!({
                "operationName": "ClaimCommunityPoints",
                "variables": {
                    "input": {
                        "channelID": channel_id,
                        "claimID": claim_id,
                    }
                },
                "extensions": {
                    "persistedQuery": {
                        "version": 1,
                        "sha256Hash": CLAIM_POINTS_HASH,
                    }
                }
            });
            if let Ok(response) = self.post_with_cookies(persisted, true) {
                if let Ok(balance) = parse_claim_points_response(&response) {
                    return Ok(balance);
                }
            }
        }
        let payload = serde_json::json!({
            "query": "mutation ClaimCommunityPoints($input: ClaimCommunityPointsInput!) { claimCommunityPoints(input: $input) { currentPoints claim { id } } }",
            "variables": {"input": {"channelID": channel_id, "claimID": claim_id}}
        });
        let response = self.post_with_cookies(payload, self.first_party)?;
        parse_claim_points_response(&response)
    }

    /// Claims a completed Twitch Drop reward instance via GQL.
    ///
    /// Returns `Ok(true)` if claimed or already claimed, `Ok(false)` otherwise.
    pub fn claim_drop(&self, drop_instance_id: &str) -> Result<bool, String> {
        if drop_instance_id.trim().is_empty() {
            return Err("drop_instance_id vacío".to_string());
        }
        let payload = serde_json::json!({
            "operationName": "DropsPage_ClaimDropRewards",
            "variables": {
                "input": {
                    "dropInstanceID": drop_instance_id,
                }
            },
            "extensions": {
                "persistedQuery": {
                    "version": 1,
                    "sha256Hash": CLAIM_DROP_HASH,
                }
            }
        });
        let response = self.post_with_cookies(payload, self.first_party)?;
        parse_drop_claim_response(&response)
    }

    /// Emotes de varios conjuntos en una sola consulta por lotes.
    ///
    /// Twitch devuelve el canal dueño de cada conjunto, que es lo que permite
    /// separar los emotes de suscripción por canal.
    ///
    /// Devuelve `(conjuntos, ids_fallidos)`: Twitch está retirando la consulta
    /// GQL de `emoteSet` y cada vez más conjuntos llegan vacíos o nulos; el
    /// llamador debe rescatar los fallidos por Helix.
    pub fn emote_sets(&self, ids: &[String]) -> (Vec<EmoteSet>, Vec<String>) {
        let ids: Vec<String> = ids
            .iter()
            .map(|id| {
                id.chars()
                    .filter(|c| c.is_ascii_alphanumeric())
                    .collect::<String>()
            })
            .filter(|id| !id.is_empty())
            .collect();
        let mut out = Vec::new();
        let mut failed = Vec::new();
        // GQL limita los alias de primer nivel a 15 por consulta.
        for chunk in ids.chunks(15) {
            let mut fields = String::new();
            for (index, id) in chunk.iter().enumerate() {
                fields.push_str(&format!(
                    "s{index}: emoteSet(id: \"{id}\") {{ owner {{ login }} emotes {{ id text }} }} "
                ));
            }
            let query = format!("query {{ {fields} }}");
            match self.post(serde_json::json!({ "query": query })) {
                Ok(response) => {
                    for (index, set_id) in chunk.iter().enumerate() {
                        match response.pointer(&format!("/data/s{index}")) {
                            Some(value) if !value.is_null() => {
                                let mut set = EmoteSet::parse(value);
                                set.id = set_id.clone();
                                if !set.emotes.is_empty() {
                                    out.push(set);
                                } else {
                                    failed.push(set_id.clone());
                                }
                            }
                            // Conjunto nulo o ausente: Helix lo rescatará.
                            _ => failed.push(chunk[index].clone()),
                        }
                    }
                }
                // Si el lote entero falla (red o GQL), no se pierden los 15:
                // se marcan como fallidos y Helix los recupera uno a uno.
                Err(_) => failed.extend(chunk.iter().cloned()),
            }
        }
        (out, failed)
    }

    /// Saldo de puntos de un canal. Solo funciona con el Client-ID web.
    pub fn points_balance(&self, login: &str) -> Result<Option<i64>, String> {
        let payload = serde_json::json!({
            "query": "query ChannelPoints($login: String!) { user(login: $login) { channel { self { communityPoints { balance } } } } }",
            "variables": {"login": login}
        });
        let response = self.post(payload)?;
        Ok(response
            .pointer("/data/user/channel/self/communityPoints/balance")
            .and_then(|balance| balance.as_i64()))
    }

    /// Fetches channel points balance, pending bonus claim, and custom rewards.
    pub fn channel_points_context(&self, login: &str) -> Result<ChannelPointsContext, String> {
        let payload = serde_json::json!({
            "query": "query ChannelPointsContext($login: String!) { user(login: $login) { id channel { id self { communityPoints { balance availableClaim { id } } } communityPointsSettings { name isEnabled customRewards { id title prompt cost backgroundColor isEnabled isPaused isInStock isUserInputRequired cooldownExpiresAt } } } } }",
            "variables": {"login": login}
        });
        let response = self.post(payload)?;
        let Some(user) = response.pointer("/data/user") else {
            return Err("canal no encontrado en GQL".to_string());
        };
        if user.is_null() {
            return Err("canal no encontrado en GQL".to_string());
        }
        let channel_id = user
            .pointer("/channel/id")
            .or_else(|| user.get("id"))
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let balance = user
            .pointer("/channel/self/communityPoints/balance")
            .and_then(|v| v.as_u64());
        let available_claim_id = user
            .pointer("/channel/self/communityPoints/availableClaim/id")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());
        let settings = user.pointer("/channel/communityPointsSettings");
        let points_name = settings
            .and_then(|s| s.get("name"))
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Puntos del canal")
            .to_string();
        let is_enabled = settings
            .and_then(|s| s.get("isEnabled"))
            .and_then(|v| v.as_bool())
            .unwrap_or(true);

        let mut rewards: Vec<CustomReward> = settings
            .and_then(|s| s.get("customRewards"))
            .and_then(|v| v.as_array())
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| {
                        let id = item.get("id")?.as_str()?.to_string();
                        let title = item
                            .get("title")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Recompensa")
                            .to_string();
                        let prompt = item
                            .get("prompt")
                            .and_then(|v| v.as_str())
                            .unwrap_or_default()
                            .to_string();
                        let cost = item.get("cost").and_then(|v| v.as_u64()).unwrap_or(0);
                        let background_color = item
                            .get("backgroundColor")
                            .and_then(|v| v.as_str())
                            .unwrap_or_default()
                            .to_string();
                        let is_enabled = item
                            .get("isEnabled")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(true);
                        let is_paused = item
                            .get("isPaused")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);
                        let is_in_stock = item
                            .get("isInStock")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(true);
                        let is_user_input_required = item
                            .get("isUserInputRequired")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);
                        let cooldown_expires_at = item
                            .get("cooldownExpiresAt")
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                            .map(|s| s.to_string());
                        Some(CustomReward {
                            id,
                            title,
                            prompt,
                            cost,
                            background_color,
                            is_enabled,
                            is_paused,
                            is_in_stock,
                            is_user_input_required,
                            cooldown_expires_at,
                        })
                    })
                    .filter(|reward| reward.is_enabled)
                    .collect()
            })
            .unwrap_or_default();
        rewards.sort_by_key(|r| r.cost);

        Ok(ChannelPointsContext {
            channel_id,
            points_name,
            is_enabled,
            balance,
            available_claim_id,
            rewards,
        })
    }

    /// Redeems a custom channel points reward via GQL.
    pub fn redeem_custom_reward(
        &self,
        channel_id: &str,
        reward: &CustomReward,
        text_input: Option<&str>,
    ) -> Result<String, String> {
        let mut input = serde_json::json!({
            "channelID": channel_id,
            "rewardID": reward.id,
            "title": reward.title,
            "cost": reward.cost,
            "transactionID": transaction_id(),
        });
        if !reward.prompt.is_empty() {
            input["prompt"] = serde_json::Value::String(reward.prompt.clone());
        }
        if let Some(text) = text_input {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                input["textInput"] = serde_json::Value::String(trimmed.to_string());
            }
        }
        let payload = serde_json::json!({
            "query": "mutation RedeemCustomReward($input: RedeemCommunityPointsCustomRewardInput!) { redeemCommunityPointsCustomReward(input: $input) { redemption { id status } error { code } } }",
            "variables": { "input": input }
        });
        let response = self.post(payload)?;
        if let Some(code) = response
            .pointer("/data/redeemCommunityPointsCustomReward/error/code")
            .and_then(|v| v.as_str())
        {
            return Err(humanize_redeem_error(code));
        }
        if let Some(errors) = response.get("errors").and_then(|v| v.as_array()) {
            if !errors.is_empty() {
                let message = errors
                    .iter()
                    .filter_map(|e| e.get("message").and_then(|m| m.as_str()))
                    .collect::<Vec<_>>()
                    .join("; ");
                if message.to_lowercase().contains("integrity") {
                    return Err("Twitch requiere verificación de integridad web para canjear esta recompensa (usa 'Abrir en Twitch')".to_string());
                }
                return Err(format!("GQL: {message}"));
            }
        }
        let id = response
            .pointer("/data/redeemCommunityPointsCustomReward/redemption/id")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        if id.is_empty() && response.pointer("/data/redeemCommunityPointsCustomReward").is_none() {
            return Err("Twitch no devolvió confirmación del canje".to_string());
        }
        Ok(id)
    }

    /// Fetches live broadcast metadata needed for the `minute-watched` beacon.
    pub fn stream_watch_info(&self, login: &str) -> Result<Option<StreamWatchInfo>, String> {
        let payload = serde_json::json!({
            "query": "query StreamWatchInfo($login: String!) { user(login: $login) { id stream { id game { id name } } } }",
            "variables": {"login": login}
        });
        let response = self.post(payload)?;
        let Some(user) = response.pointer("/data/user") else {
            return Ok(None);
        };
        let Some(stream) = user.get("stream").filter(|s| !s.is_null()) else {
            return Ok(None);
        };
        let channel_id = user
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let broadcast_id = stream
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        if channel_id.is_empty() || broadcast_id.is_empty() {
            return Ok(None);
        }
        let game_id = stream
            .pointer("/game/id")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let game_name = stream
            .pointer("/game/name")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        Ok(Some(StreamWatchInfo {
            channel: login.trim().to_lowercase(),
            channel_id,
            broadcast_id,
            game_id,
            game_name,
        }))
    }

    /// Resolves and caches Twitch's current Spade tracking endpoint from the
    /// channel's web settings script, falling back to `SPADE_URL`.
    fn resolve_spade_url(&self, channel: &str) -> String {
        if let Ok(guard) = self.spade_url.lock() {
            if let Some(url) = guard.as_ref() {
                return url.clone();
            }
        }
        let discovered = self
            .discover_spade_url(channel)
            .unwrap_or_else(|| SPADE_URL.to_string());
        if let Ok(mut guard) = self.spade_url.lock() {
            *guard = Some(discovered.clone());
        }
        discovered
    }

    fn discover_spade_url(&self, channel: &str) -> Option<String> {
        let page_url = format!("https://www.twitch.tv/{channel}");
        let html = self
            .http
            .get(&page_url)
            .header("User-Agent", USER_AGENT)
            .send()
            .ok()?
            .text()
            .ok()?;
        let settings_url = extract_between(&html, "https://static.twitchcdn.net/config/settings.", ".js")
            .map(|mid| format!("https://static.twitchcdn.net/config/settings.{mid}.js"))?;
        let js = self
            .http
            .get(&settings_url)
            .header("User-Agent", USER_AGENT)
            .send()
            .ok()?
            .text()
            .ok()?;
        let raw = extract_between(&js, "\"spade_url\":\"", "\"")
            .or_else(|| extract_between(&js, "\"beacon_url\":\"", "\""))?;
        if raw.starts_with("https://") {
            Some(raw.to_string())
        } else {
            None
        }
    }

    /// Sends a `minute-watched` heartbeat to Twitch's Spade endpoint so watch
    /// time accumulates channel points and drops automatically.
    pub fn send_minute_watched(
        &self,
        info: &StreamWatchInfo,
        user_id: &str,
    ) -> Result<bool, String> {
        let game = if !info.game_name.is_empty() {
            info.game_name.as_str()
        } else {
            info.game_id.as_str()
        };
        let payload = serde_json::json!([{
            "event": "minute-watched",
            "properties": {
                "broadcast_id": info.broadcast_id,
                "channel": info.channel,
                "channel_id": info.channel_id,
                "player": "site",
                "user_id": user_id,
                "game": game,
                "live": true,
            }
        }]);
        let encoded = BASE64.encode(payload.to_string().as_bytes());
        let encoded_form = encode_form_component(&encoded);
        let body = format!("data={encoded_form}");
        let endpoint = self.resolve_spade_url(&info.channel);
        let response = self
            .http
            .post(&endpoint)
            .header("User-Agent", USER_AGENT)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("Referer", format!("https://www.twitch.tv/{}", info.channel))
            .header("Origin", "https://www.twitch.tv")
            .body(body)
            .send()
            .map_err(|err| err.to_string())?;
        let status = response.status();
        if status.as_u16() == 204 || status.is_success() {
            Ok(true)
        } else {
            Err(format!("Spade ({endpoint}) respondió {status}"))
        }
    }
}

fn extract_between<'a>(haystack: &'a str, prefix: &str, suffix: &str) -> Option<&'a str> {
    let start = haystack.find(prefix)? + prefix.len();
    let rest = &haystack[start..];
    let end = rest.find(suffix)?;
    Some(&rest[..end])
}

/// Validates an OAuth token against `id.twitch.tv/oauth2/validate` and returns its `user_id`.
pub fn validate_token_user_id(token: &str) -> Result<String, String> {
    let clean = token
        .trim()
        .strip_prefix("oauth:")
        .unwrap_or(token.trim());
    if clean.is_empty() {
        return Err("token vacío".to_string());
    }
    let http = reqwest::blocking::Client::builder()
        .user_agent(TV_USER_AGENT)
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|err| err.to_string())?;
    let resp = http
        .get(VALIDATE_URL)
        .header("Authorization", format!("OAuth {clean}"))
        .send()
        .map_err(|err| err.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("validate respondió {}", resp.status()));
    }
    let value: serde_json::Value = resp.json().map_err(|err| err.to_string())?;
    value
        .get("user_id")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .ok_or_else(|| "respuesta sin user_id".to_string())
}

/// Runs Twitch Android TV OAuth Device Code Flow on a background thread.
pub fn spawn_device_auth(tx: Sender<DeviceAuthEvent>, stop: Arc<AtomicBool>) {
    let _ = std::thread::Builder::new()
        .name("device-auth".into())
        .spawn(move || {
            let device_id = transaction_id();
            let http = match reqwest::blocking::Client::builder()
                .user_agent(TV_USER_AGENT)
                .timeout(Duration::from_secs(15))
                .build()
            {
                Ok(client) => client,
                Err(err) => {
                    let _ = tx.send(DeviceAuthEvent::Failed(err.to_string()));
                    return;
                }
            };

            let scopes = "channel_read chat:read user_blocks_edit user_blocks_read user_follows_edit user_read";
            let start_body = form_urlencoded(&[("client_id", TV_CLIENT_ID), ("scopes", scopes)]);
            let start_resp = http
                .post(DEVICE_AUTH_URL)
                .header("Accept", "application/json")
                .header("Content-Type", "application/x-www-form-urlencoded")
                .header("Client-Id", TV_CLIENT_ID)
                .header("Origin", "https://android.tv.twitch.tv")
                .header("Referer", "https://android.tv.twitch.tv/")
                .header("X-Device-Id", &device_id)
                .body(start_body)
                .send();
            let start_resp = match start_resp {
                Ok(r) => r,
                Err(err) => {
                    let _ = tx.send(DeviceAuthEvent::Failed(format!(
                        "No se pudo iniciar el código de Twitch: {err}"
                    )));
                    return;
                }
            };
            let status = start_resp.status();
            let text = start_resp.text().unwrap_or_default();
            if !status.is_success() {
                let _ = tx.send(DeviceAuthEvent::Failed(format!(
                    "Twitch rechazó el inicio de dispositivo ({status})"
                )));
                return;
            }
            let prompt = match parse_device_code_response(&text) {
                Ok(p) => p,
                Err(err) => {
                    let _ = tx.send(DeviceAuthEvent::Failed(err));
                    return;
                }
            };
            let device_code = prompt.device_code.clone();
            let mut interval = prompt.interval.max(3);
            let deadline = Instant::now() + Duration::from_secs(prompt.expires_in.max(60));
            let _ = tx.send(DeviceAuthEvent::Code(prompt));

            while !stop.load(Ordering::Relaxed) && Instant::now() < deadline {
                let wait_until = Instant::now() + Duration::from_secs(interval);
                while !stop.load(Ordering::Relaxed) && Instant::now() < wait_until {
                    std::thread::sleep(Duration::from_millis(200));
                }
                if stop.load(Ordering::Relaxed) {
                    return;
                }
                let poll_body = form_urlencoded(&[
                    ("client_id", TV_CLIENT_ID),
                    ("device_code", device_code.as_str()),
                    ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ]);
                let poll = http
                    .post(DEVICE_TOKEN_URL)
                    .header("Accept", "application/json")
                    .header("Content-Type", "application/x-www-form-urlencoded")
                    .header("Client-Id", TV_CLIENT_ID)
                    .header("Origin", "https://android.tv.twitch.tv")
                    .header("Referer", "https://android.tv.twitch.tv/")
                    .header("X-Device-Id", &device_id)
                    .body(poll_body)
                    .send();
                let resp = match poll {
                    Ok(r) => r,
                    Err(_) => continue,
                };
                let poll_status = resp.status();
                let body = resp.text().unwrap_or_default();
                if poll_status.is_success() {
                    if let Ok(value) = serde_json::from_str::<serde_json::Value>(&body) {
                        if let Some(token) = value
                            .get("access_token")
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                        {
                            let _ = tx.send(DeviceAuthEvent::Authorized(token.to_string()));
                            return;
                        }
                    }
                    let _ = tx.send(DeviceAuthEvent::Failed(
                        "Twitch no devolvió access_token".to_string(),
                    ));
                    return;
                }
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(&body) {
                    let msg = value
                        .get("message")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default();
                    if msg.eq_ignore_ascii_case("slow_down") {
                        interval = (interval + 2).min(15);
                    } else if msg.eq_ignore_ascii_case("invalid device code")
                        || msg.eq_ignore_ascii_case("access_denied")
                    {
                        let _ = tx.send(DeviceAuthEvent::Failed(format!(
                            "Autorización cancelada o inválida ({msg})"
                        )));
                        return;
                    }
                }
            }
            if !stop.load(Ordering::Relaxed) {
                let _ = tx.send(DeviceAuthEvent::Failed(
                    "El código expiró antes de autorizarlo en Twitch".to_string(),
                ));
            }
        });
}

fn parse_device_code_response(text: &str) -> Result<DeviceFlowPrompt, String> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|err| format!("respuesta inválida: {err}"))?;
    let device_code = value
        .get("device_code")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "falta device_code".to_string())?
        .to_string();
    let user_code = value
        .get("user_code")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "falta user_code".to_string())?
        .to_string();
    let verification_uri = value
        .get("verification_uri")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("https://www.twitch.tv/activate")
        .to_string();
    let interval = value.get("interval").and_then(|v| v.as_u64()).unwrap_or(5);
    let expires_in = value
        .get("expires_in")
        .and_then(|v| v.as_u64())
        .unwrap_or(1800);
    Ok(DeviceFlowPrompt {
        device_code,
        user_code,
        verification_uri,
        interval,
        expires_in,
    })
}

fn parse_claim_points_response(response: &serde_json::Value) -> Result<i64, String> {
    if let Some(errors) = response.get("errors").and_then(|errors| errors.as_array()) {
        if !errors.is_empty() && response.get("data").is_none() {
            let message = errors
                .iter()
                .filter_map(|error| error.get("message").and_then(|m| m.as_str()))
                .collect::<Vec<_>>()
                .join("; ");
            return Err(format!("GQL: {message}"));
        }
    }
    match response.pointer("/data/claimCommunityPoints") {
        Some(serde_json::Value::Null) => Ok(-1),
        Some(value) => Ok(value
            .get("currentPoints")
            .and_then(|points| points.as_i64())
            .unwrap_or(-1)),
        None => Err("respuesta GQL sin datos".to_string()),
    }
}

fn parse_drop_claim_response(response: &serde_json::Value) -> Result<bool, String> {
    if let Some(errors) = response.get("errors").and_then(|errors| errors.as_array()) {
        if !errors.is_empty() && response.get("data").is_none() {
            let message = errors
                .iter()
                .filter_map(|error| error.get("message").and_then(|m| m.as_str()))
                .collect::<Vec<_>>()
                .join("; ");
            return Err(format!("GQL: {message}"));
        }
    }
    let status = response
        .pointer("/data/claimDropRewards/status")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    Ok(matches!(
        status,
        "ELIGIBLE_FOR_ALL" | "DROP_INSTANCE_ALREADY_CLAIMED"
    ))
}

fn form_urlencoded(pairs: &[(&str, &str)]) -> String {
    let mut out = String::new();
    for (idx, (k, v)) in pairs.iter().enumerate() {
        if idx > 0 {
            out.push('&');
        }
        push_urlencoded(&mut out, k);
        out.push('=');
        push_urlencoded(&mut out, v);
    }
    out
}

fn push_urlencoded(out: &mut String, input: &str) {
    for &b in input.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else if b == b' ' {
            out.push('+');
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
}

fn encode_form_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    for ch in input.chars() {
        match ch {
            '+' => out.push_str("%2B"),
            '/' => out.push_str("%2F"),
            '=' => out.push_str("%3D"),
            _ => out.push(ch),
        }
    }
    out
}

fn transaction_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = TX_COUNTER.fetch_add(1, Ordering::Relaxed) as u128;
    let pid = std::process::id() as u128;
    let mixed = nanos ^ (seq.wrapping_mul(0x9E37_79B9_7F4A_7C15)) ^ (pid << 64);
    format!("{mixed:032x}")
}

fn humanize_redeem_error(code: &str) -> String {
    match code {
        "NOT_ENOUGH_BALANCE" => "No tienes suficientes puntos del canal".to_string(),
        "REWARD_PAUSED" => "Esta recompensa está pausada por el streamer".to_string(),
        "OUT_OF_STOCK" | "MAX_PER_STREAM_REACHED" => {
            "Esta recompensa alcanzó el límite de canjes del directo".to_string()
        }
        "MAX_PER_USER_PER_STREAM_REACHED" => {
            "Ya alcanzaste tu límite de canjes para esta recompensa".to_string()
        }
        "ON_COOLDOWN" | "COOLDOWN" => "Esta recompensa está en enfriamiento".to_string(),
        "TEXT_INPUT_REQUIRED" => "Esta recompensa requiere escribir un mensaje".to_string(),
        "SUBSCRIBER_ONLY" => "Esta recompensa es solo para suscriptores".to_string(),
        "FAILED_INTEGRITY_CHECK" | "INTEGRITY" => {
            "Twitch requiere verificación web para este canje (usa 'Abrir en Twitch')".to_string()
        }
        other => format!("No se pudo canjear ({other})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emote_sets_are_listed() {
        let token = crate::config::load_token().unwrap_or_default();
        let client = GqlClient::new(&token).unwrap();
        let (sets, failed) = client
            .emote_sets(&["0".to_string(), "301593312".to_string()]);
        for set in &sets {
            println!("{}: {} emotes", set.owner, set.emotes.len());
        }
        if !failed.is_empty() {
            println!("conjuntos sin datos en GQL: {failed:?}");
        }
        assert!(!sets.is_empty(), "no se listaron emotes");
        assert!(
            sets.iter().any(|set| !set.owner.is_empty()),
            "ningún conjunto trajo dueño"
        );
    }

    #[test]
    fn parses_device_code_response() {
        let raw = r#"{"device_code":"dev123","user_code":"ABCD1234","verification_uri":"https://www.twitch.tv/activate","interval":5,"expires_in":1800}"#;
        let parsed = parse_device_code_response(raw).expect("should parse device response");
        assert_eq!(parsed.device_code, "dev123");
        assert_eq!(parsed.user_code, "ABCD1234");
        assert_eq!(parsed.verification_uri, "https://www.twitch.tv/activate");
        assert_eq!(parsed.interval, 5);
        assert_eq!(parsed.expires_in, 1800);
    }

    #[test]
    fn parses_claim_points_and_drop_responses() {
        let pts = serde_json::json!({"data":{"claimCommunityPoints":{"currentPoints":1250}}});
        assert_eq!(parse_claim_points_response(&pts).unwrap(), 1250);

        let already = serde_json::json!({"data":{"claimCommunityPoints":null}});
        assert_eq!(parse_claim_points_response(&already).unwrap(), -1);

        let drop_ok = serde_json::json!({"data":{"claimDropRewards":{"status":"ELIGIBLE_FOR_ALL"}}});
        assert!(parse_drop_claim_response(&drop_ok).unwrap());

        let drop_dup = serde_json::json!({"data":{"claimDropRewards":{"status":"DROP_INSTANCE_ALREADY_CLAIMED"}}});
        assert!(parse_drop_claim_response(&drop_dup).unwrap());

        let drop_no = serde_json::json!({"data":{"claimDropRewards":{"status":"NOT_ELIGIBLE"}}});
        assert!(!parse_drop_claim_response(&drop_no).unwrap());
    }
}
