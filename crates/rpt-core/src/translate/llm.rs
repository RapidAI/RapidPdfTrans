//! Generic OpenAI-compatible chat client.
//!
//! The maclaw preset is this client with base URL
//! `https://hub.mypapers.top/api/llm/v1` and model `auto`. The official
//! MaClawSrv REST API (RapidAI/MaClaw) is an agent control plane, not a
//! document translator. Its own connectivity check reports `protocol: openai`
//! and `wire_api: chat_completions`, so translation uses that wire.
//!
//! The API key is read only from the environment: `RPT_LLM_API_KEY`, or
//! `OPENAI_API_KEY` when no `RPT_LLM_*` variable is set (see [`LlmEnv`]). It
//! is never taken from options JSON, and [`Debug`] prints it as `redacted`.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::error::{Error, Result};
use crate::translate::{TranslateOptions, Translator};

pub struct LlmTranslator {
    base_url: String,
    model: String,
    api_key: String,
    temperature: f32,
    max_tokens: Option<u32>,
    timeout: Duration,
    /// Shared pool. Cloning the agent into a timeout thread reuses idle TLS
    /// connections. A stalled call keeps only the connection it checked out.
    agent: ureq::Agent,
    /// Retries of a timed-out or dropped call. The job binds this so stderr
    /// progress can show that the process is retrying rather than idle.
    retries: Mutex<Arc<AtomicUsize>>,
    /// `connect` while the socket, TLS handshake, and response headers are in
    /// flight; `recv-body` while the body is read. The job binds this.
    phase: Mutex<Arc<Mutex<String>>>,
    /// Successful `(system, user)` replies. Errors are not stored.
    cache: Mutex<HashMap<(String, String), String>>,
    /// Consecutive connect/network failures, shared by every worker that
    /// uses this client.
    breaker: Mutex<ConnectBreaker>,
}

impl std::fmt::Debug for LlmTranslator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LlmTranslator")
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("api_key", &"redacted")
            .field("temperature", &self.temperature)
            .finish()
    }
}

/// Where the LLM environment settings come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LlmEnvSource {
    /// `RPT_LLM_API_KEY`, `RPT_LLM_BASE_URL`, `RPT_LLM_MODEL`.
    Rpt,
    /// `OPENAI_API_KEY`, `OPENAI_BASE_URL`, `OPENAI_MODEL`, the variables an
    /// agent host injects for its selected model.
    OpenAi,
}

impl LlmEnvSource {
    pub fn key_var(self) -> &'static str {
        match self {
            Self::Rpt => "RPT_LLM_API_KEY",
            Self::OpenAi => "OPENAI_API_KEY",
        }
    }

    pub fn base_url_var(self) -> &'static str {
        match self {
            Self::Rpt => "RPT_LLM_BASE_URL",
            Self::OpenAi => "OPENAI_BASE_URL",
        }
    }

    pub fn model_var(self) -> &'static str {
        match self {
            Self::Rpt => "RPT_LLM_MODEL",
            Self::OpenAi => "OPENAI_MODEL",
        }
    }
}

/// LLM settings from the environment.
///
/// The `RPT_LLM_*` group wins as a whole: when any of its three variables is
/// set, the `OPENAI_*` group is ignored, so a key from one group is never sent
/// to an endpoint from the other. Only when no `RPT_LLM_*` variable is set are
/// `OPENAI_API_KEY`, `OPENAI_BASE_URL`, and `OPENAI_MODEL` used. CLI flags and
/// options JSON (`--model`, `--base-url`) still win over both groups.
#[derive(Clone, PartialEq, Eq)]
pub struct LlmEnv {
    pub source: LlmEnvSource,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub model: Option<String>,
}

impl std::fmt::Debug for LlmEnv {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LlmEnv")
            .field("source", &self.source)
            .field("api_key", &self.api_key.as_ref().map(|_| "redacted"))
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .finish()
    }
}

impl LlmEnv {
    pub fn from_env() -> Self {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    /// Resolve from any variable lookup. Blank values count as unset.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Self {
        let read = |name: &str| {
            lookup(name)
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        };
        let group = |source: LlmEnvSource| Self {
            source,
            api_key: read(source.key_var()),
            base_url: read(source.base_url_var()),
            model: read(source.model_var()),
        };
        let rpt = group(LlmEnvSource::Rpt);
        if rpt.is_configured() {
            return rpt;
        }
        let openai = group(LlmEnvSource::OpenAi);
        if openai.is_configured() {
            openai
        } else {
            rpt
        }
    }

    pub fn is_configured(&self) -> bool {
        self.api_key.is_some() || self.base_url.is_some() || self.model.is_some()
    }

    /// The key, and for the `OPENAI_*` group also an endpoint and a model
    /// unless the options supply them. The built-in gateway and its `auto`
    /// model are not used for an `OPENAI_API_KEY`, so that key is not sent to
    /// a host it was not issued for. Errors name the missing variable and
    /// never contain a value.
    pub fn require(&self, opts: &TranslateOptions) -> Result<String> {
        let Some(key) = self.api_key.clone() else {
            return Err(Error::Translate(match self.source {
                LlmEnvSource::Rpt => "RPT_LLM_API_KEY is not set; set RPT_LLM_API_KEY (or OPENAI_API_KEY, OPENAI_BASE_URL and OPENAI_MODEL) in the environment".into(),
                LlmEnvSource::OpenAi => "OPENAI_API_KEY is not set; the API key is accepted only from the environment".into(),
            }));
        };
        if self.source == LlmEnvSource::OpenAi {
            let given = |value: Option<&str>| value.map(str::trim).is_some_and(|v| !v.is_empty());
            if !given(opts.base_url.as_deref()) && self.base_url.is_none() {
                return Err(Error::Translate(
                    "OPENAI_BASE_URL is not set; OPENAI_API_KEY needs an OpenAI-compatible endpoint (or pass --base-url)".into(),
                ));
            }
            if !given(opts.model.as_deref()) && self.model.is_none() {
                return Err(Error::Translate(
                    "OPENAI_MODEL is not set; OPENAI_API_KEY needs a model name (or pass --model)"
                        .into(),
                ));
            }
        }
        Ok(key)
    }
}

impl LlmTranslator {
    /// Build from the environment ([`LlmEnv`]). Options win over it.
    pub fn from_env(opts: &TranslateOptions) -> Result<Self> {
        let key = LlmEnv::from_env().require(opts)?;
        Self::with_key(opts, key)
    }

    pub fn with_key(opts: &TranslateOptions, api_key: impl Into<String>) -> Result<Self> {
        let api_key = api_key.into();
        let timeout = Duration::from_secs(opts.timeout_secs.max(1));
        Ok(Self {
            base_url: opts.resolved_base_url(),
            model: opts.resolved_model(),
            api_key,
            temperature: opts.temperature,
            max_tokens: opts.max_tokens,
            timeout,
            agent: deadline_agent(timeout),
            retries: Mutex::new(Arc::new(AtomicUsize::new(0))),
            phase: Mutex::new(Arc::new(Mutex::new(String::new()))),
            cache: Mutex::new(HashMap::new()),
            breaker: Mutex::new(ConnectBreaker::default()),
        })
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }
}

impl Translator for LlmTranslator {
    fn bind_retries(&self, counter: Arc<AtomicUsize>) {
        if let Ok(mut slot) = self.retries.lock() {
            *slot = counter;
        }
    }

    fn bind_phase(&self, phase: Arc<Mutex<String>>) {
        if let Ok(mut slot) = self.phase.lock() {
            *slot = phase;
        }
    }

    fn arm_segment_budget(&self, budget: Duration) {
        SEGMENT_DEADLINE.with(|slot| slot.set(Some(Instant::now() + budget)));
        CALL_TIMEOUT.with(|slot| slot.set(Some(call_timeout_for(self.timeout, budget))));
    }

    fn clear_segment_budget(&self) {
        SEGMENT_DEADLINE.with(|slot| slot.set(None));
        CALL_TIMEOUT.with(|slot| slot.set(None));
    }

    fn segment_budget_expired(&self) -> bool {
        SEGMENT_DEADLINE.with(|slot| {
            slot.get()
                .is_some_and(|deadline| Instant::now() >= deadline)
        })
    }

    fn segment_budget_armed(&self) -> bool {
        SEGMENT_DEADLINE.with(|slot| slot.get().is_some())
    }

    fn complete(&self, system: &str, user: &str) -> Result<String> {
        let key = (system.to_string(), user.to_string());
        if let Ok(guard) = self.cache.lock() {
            if let Some(hit) = guard.get(&key) {
                return Ok(hit.clone());
            }
        }
        // Four attempts, but one call stops after about two timeouts, and a
        // segment budget stops the chain before the next attempt. A stalled
        // segment used to stack those calls for many minutes.
        let mut delay = Duration::from_secs(2);
        let mut last = None;
        let started = Instant::now();
        let call_limit = self.call_timeout().saturating_mul(2);
        for attempt in 0..4 {
            if self.segment_budget_expired() {
                return Err(Error::Translate("timeout: segment".into()));
            }
            self.wait_for_network();
            if attempt > 0 && started.elapsed() >= call_limit {
                return Err(last.unwrap_or_else(|| Error::Translate("timeout: segment".into())));
            }
            match self.complete_once(system, user) {
                Ok(text) => {
                    self.note_network(false);
                    if let Ok(mut guard) = self.cache.lock() {
                        guard.insert(key, text.clone());
                    }
                    return Ok(text);
                }
                Err(err) if request_retryable(&err) && attempt < 3 => {
                    self.note_network(transport_outage(&err.to_string()));
                    if self.segment_budget_expired() || started.elapsed() + delay >= call_limit {
                        return Err(err);
                    }
                    self.note_retry();
                    if let Ok(phase) = self.phase.lock() {
                        set_phase(Some(&phase), "retry");
                    }
                    std::thread::sleep(delay);
                    delay *= 2;
                    last = Some(err);
                }
                Err(err) => {
                    self.note_network(transport_outage(&err.to_string()));
                    return Err(err);
                }
            }
        }
        Err(last.unwrap_or_else(|| Error::Translate("LLM request failed".into())))
    }
}


/// Consecutive connect/network failures before every worker cools down.
const BREAKER_TRIP: u32 = 3;
/// First cooldown; it doubles on each further failure while the endpoint
/// stays unreachable, up to the cap.
const COOLDOWN_BASE: Duration = Duration::from_secs(2);
const COOLDOWN_CAP: Duration = Duration::from_secs(15);

/// Shared across worker threads. When the gateway stops accepting
/// connections, concurrent workers used to keep retrying at once, and each
/// failed batch was split into single-segment calls. After
/// `BREAKER_TRIP` connect/network failures in a row, workers wait out a
/// short, bounded cooldown together instead. Any reply from the server
/// (even an HTTP error) shows the network is back and resets the count.
#[derive(Debug, Default)]
struct ConnectBreaker {
    consecutive: u32,
    /// Cooldowns started since the last success; sets the next length.
    trips: u32,
    cool_until: Option<Instant>,
}

impl ConnectBreaker {
    fn cooldown(&self) -> Duration {
        COOLDOWN_BASE
            .saturating_mul(1u32 << self.trips.min(4))
            .min(COOLDOWN_CAP)
    }

    /// How long a caller must wait before it may send, if at all.
    fn remaining(&self, now: Instant) -> Option<Duration> {
        self.cool_until
            .and_then(|until| until.checked_duration_since(now))
            .filter(|left| !left.is_zero())
    }

    /// Record one attempt. `outage` is true only for connect/network failures.
    fn note(&mut self, outage: bool, now: Instant) {
        if !outage {
            *self = Self::default();
            return;
        }
        self.consecutive += 1;
        if self.consecutive >= BREAKER_TRIP && self.remaining(now).is_none() {
            self.cool_until = Some(now + self.cooldown());
            self.trips += 1;
            // Count again from zero so the next cooldown needs another run
            // of failures rather than firing on every later failure.
            self.consecutive = 0;
        }
    }
}

/// The request never reached the server or lost the connection: a connect,
/// resolve, or socket failure. A timeout while waiting for the model's
/// reply is not an outage, and neither is any HTTP status.
pub(crate) fn transport_outage(msg: &str) -> bool {
    let msg = msg.to_ascii_lowercase();
    msg.contains("timeout: tcp connect")
        || msg.contains("timeout: resolve")
        || msg.contains("connection failed")
        || msg.contains("host not found")
        || msg.contains("connection refused")
        || msg.contains("network is unreachable")
        || msg.contains("no route to host")
        || connection_dropped(&msg)
}

impl LlmTranslator {
    /// Pause while the shared cooldown runs. The wait ends early when this
    /// segment's budget is spent, so a cooldown never outlives the budget.
    fn wait_for_network(&self) {
        loop {
            let left = self
                .breaker
                .lock()
                .ok()
                .and_then(|state| state.remaining(Instant::now()));
            let Some(left) = left else {
                return;
            };
            if self.segment_budget_expired() {
                return;
            }
            std::thread::sleep(left.min(Duration::from_millis(100)));
        }
    }

    fn note_network(&self, outage: bool) {
        if let Ok(mut state) = self.breaker.lock() {
            let before = state.cool_until;
            state.note(outage, Instant::now());
            if outage && state.cool_until != before {
                if let Some(until) = state.cool_until {
                    eprintln!(
                        "rpt: network: connect failures in a row; pausing requests for {}s",
                        until.saturating_duration_since(Instant::now()).as_secs() + 1
                    );
                }
            }
        }
    }
}

thread_local! {
    static SEGMENT_DEADLINE: Cell<Option<Instant>> = const { Cell::new(None) };
    static CALL_TIMEOUT: Cell<Option<Duration>> = const { Cell::new(None) };
}

/// A retry round arms a longer segment budget. Each call in it may wait half
/// that budget, so a gateway that is slow to accept a connection gets more
/// time on the later rounds instead of the same 60 s that already failed.
pub(crate) fn call_timeout_for(base: Duration, budget: Duration) -> Duration {
    (budget / 2).max(base)
}

impl LlmTranslator {
    fn call_timeout(&self) -> Duration {
        CALL_TIMEOUT
            .with(|slot| slot.get())
            .unwrap_or(self.timeout)
            .max(self.timeout)
    }

    fn complete_once(&self, system: &str, user: &str) -> Result<String> {
        match self.complete_capped(system, user, 1) {
            // Ask again with room for the thinking. The cap still bounds a
            // reply that runs away after it.
            // A short label's 512-token cap times four is still only 2048, and
            // a reasoning model can spend that too (23658 `ref`, `17`). The
            // last ask has a fixed floor of 8192 tokens.
            Err(err) if err.to_string().contains(THINKING_CAP) => {
                match self.complete_capped(system, user, 4) {
                    Err(err) if err.to_string().contains(THINKING_CAP) => {
                        let base = self
                            .max_tokens
                            .unwrap_or_else(|| reply_token_cap(user))
                            .max(1);
                        self.complete_capped(system, user, (8192 / base).max(5))
                    }
                    other => other,
                }
            }
            other => other,
        }
    }

    fn complete_capped(&self, system: &str, user: &str, scale: u32) -> Result<String> {
        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));
        let mut body = json!({
            "model": self.model,
            "temperature": self.temperature,
            "messages": [
                {"role": "system", "content": system},
                {"role": "user", "content": user},
            ]
        });
        // A reply far longer than its source is a runaway (the model acting on
        // prompt-like text). The cap stops it early; the batch then splits.
        let max_tokens = self
            .max_tokens
            .unwrap_or_else(|| reply_token_cap(user))
            .saturating_mul(scale);
        body["max_tokens"] = json!(max_tokens);
        // ureq's socket timeout does not always interrupt a stalled TLS read.
        // A thread deadline makes `timeout: global` real so a batch can split.
        // The worker clones the shared agent: idle connections are reused, and
        // a stalled call holds only the socket it already checked out.
        let api_key = self.api_key.clone();
        // Cloning the agent is an Arc clone. The request itself runs on the
        // worker so a blocked DNS lookup or a pool wait is still inside the
        // deadline, not on the caller before `recv_timeout`.
        let timeout = self.call_timeout();
        // A longer call opens fresh connections. A pooled socket that stalled
        // the first attempt is not reused.
        let agent = if timeout > self.timeout {
            deadline_agent(timeout)
        } else {
            self.agent.clone()
        };
        let phase = self.phase.lock().ok().map(|slot| Arc::clone(&slot));
        set_phase(phase.as_deref(), "connect");
        let phase_for_thread = phase.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(post_chat(
                &agent,
                &url,
                &api_key,
                body,
                phase_for_thread.as_deref(),
            ));
        });
        match rx.recv_timeout(timeout) {
            Ok(result) => result,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                let label = phase
                    .as_ref()
                    .and_then(|slot| slot.lock().ok())
                    .map(|guard| guard.clone())
                    .filter(|label| !label.is_empty())
                    .unwrap_or_else(|| "global".to_string());
                Err(Error::Translate(format!("timeout: {label}")))
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                Err(Error::Translate("LLM request failed".into()))
            }
        }
    }
}

/// Seconds a TCP connect (and the DNS lookup before it) may take before the
/// attempt fails. A stalled connect used to sit for the whole request
/// timeout (60 s by default), and the watchdog logged it as stuck in
/// connect. RPT_CONNECT_TIMEOUT_SECS overrides the default.
const DEFAULT_CONNECT_TIMEOUT_SECS: u64 = 15;

/// The connect budget: short by default, never longer than the request
/// timeout. Waiting for the model (response headers and body) keeps the
/// full request timeout.
pub(crate) fn connect_timeout_for(timeout: Duration) -> Duration {
    let secs = std::env::var("RPT_CONNECT_TIMEOUT_SECS")
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|secs| *secs > 0)
        .unwrap_or(DEFAULT_CONNECT_TIMEOUT_SECS);
    Duration::from_secs(secs).min(timeout).max(Duration::from_millis(1))
}

/// One budget for the whole call and for each phase. `timeout_global` alone
/// does not start the resolver watchdog, and a body that trickles can outlive
/// a header timeout. Connect covers the TCP socket and the TLS handshake.
pub(crate) fn deadline_agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .timeout_resolve(Some(connect_timeout_for(timeout)))
        .timeout_connect(Some(connect_timeout_for(timeout)))
        .timeout_send_request(Some(timeout))
        .timeout_send_body(Some(timeout))
        .timeout_recv_response(Some(timeout))
        .timeout_recv_body(Some(timeout))
        .proxy(None)
        .build()
        .into()
}

fn set_phase(phase: Option<&Mutex<String>>, label: &str) {
    if let Some(phase) = phase {
        if let Ok(mut slot) = phase.lock() {
            *slot = label.to_string();
        }
    }
}

fn post_chat(
    agent: &ureq::Agent,
    url: &str,
    api_key: &str,
    body: Value,
    phase: Option<&Mutex<String>>,
) -> Result<String> {
    // DNS, TCP, TLS, request bytes, and response headers share this label.
    set_phase(phase, "connect");
    let mut response = agent
        .post(url)
        .config()
        .http_status_as_error(false)
        .build()
        .header("Authorization", &format!("Bearer {api_key}"))
        .header("Content-Type", "application/json")
        .send_json(&body)
        .map_err(|err| http_error(err, api_key))?;
    let status = response.status().as_u16();
    if status >= 400 {
        // The gateway's reason (`max_tokens too large`, `model busy`) is in
        // the body. Without it a 400 reads the same as an upstream hiccup.
        let text = response
            .body_mut()
            .with_config()
            .limit(4096)
            .read_to_string()
            .unwrap_or_default();
        return Err(Error::Translate(scrub_secrets(
            &status_message(status, &text),
            api_key,
        )));
    }
    set_phase(phase, "recv-body");
    let parsed: Value = response
        .into_body()
        .read_json()
        .map_err(|err| Error::Translate(scrub_secrets(&err.to_string(), api_key)))?;
    if parsed
        .pointer("/choices/0/finish_reason")
        .and_then(|v| v.as_str())
        == Some("length")
    {
        if reasoning_spent_cap(&parsed) {
            return Err(Error::Translate(format!(
                "{THINKING_CAP} (finish_reason length)"
            )));
        }
        return Err(Error::Translate(
            "LLM reply too long for its source (finish_reason length)".into(),
        ));
    }
    parsed
        .pointer("/choices/0/message/content")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .ok_or_else(|| {
            Error::Translate(
                "LLM response had empty message.content (reasoning tokens are ignored)".into(),
            )
        })
}

/// Output tokens allowed for one request: about three times the user
/// message's token count (a translation is roughly as long as its source),
/// never below 512 and never above 4096.
const THINKING_CAP: &str = "LLM reasoning used the reply budget";

/// A reasoning model can spend most of a short title's 512-token cap on
/// thinking and stop before it writes the JSON. That is not a runaway reply.
fn reasoning_spent_cap(parsed: &Value) -> bool {
    let completion = parsed
        .pointer("/usage/completion_tokens")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let reasoning = parsed
        .pointer("/usage/completion_tokens_details/reasoning_tokens")
        .or_else(|| parsed.pointer("/usage/completion_thinking_tokens"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    completion > 0 && reasoning * 2 >= completion
}

pub(crate) fn reply_token_cap(user: &str) -> u32 {
    let source_tokens = user.chars().count() / 4;
    (source_tokens * 3).clamp(512, 4096) as u32
}

/// `LLM HTTP status 400: <first 200 chars of the reply body>`.
fn status_message(status: u16, body: &str) -> String {
    let detail: String = body.split_whitespace().collect::<Vec<_>>().join(" ");
    let detail: String = detail.chars().take(200).collect();
    if detail.is_empty() {
        format!("LLM HTTP status {status}")
    } else {
        format!("LLM HTTP status {status}: {detail}")
    }
}

fn http_error(err: ureq::Error, api_key: &str) -> Error {
    let msg = match err {
        ureq::Error::StatusCode(code) => format!("LLM HTTP status {code}"),
        // Named apart from the thread deadline's timeout label, which
        // also covers waiting for the model's response headers.
        ureq::Error::Timeout(ureq::Timeout::Connect) => "timeout: tcp connect".to_string(),
        other => other.to_string(),
    };
    Error::Translate(scrub_secrets(&msg, api_key))
}

fn request_retryable(err: &Error) -> bool {
    let msg = err.to_string();
    if crate::translate::guard::gateway_refused(&msg) {
        return false;
    }
    http_status_retryable(err) || msg.to_ascii_lowercase().contains("timeout")
}

fn http_status_retryable(err: &Error) -> bool {
    let msg = err.to_string();
    // The pooled gateway passes an upstream hiccup through as 400; the same
    // batch succeeds on the next call (guide p1 lost eight paragraphs).
    ["400", "409", "429", "500", "502", "503", "504"]
        .iter()
        .any(|code| msg.contains(&format!("HTTP status {code}")))
        || connection_dropped(&msg)
}

impl LlmTranslator {
    fn note_retry(&self) {
        if let Ok(counter) = self.retries.lock() {
            counter.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// A gateway that closes the socket mid-response.
pub(crate) fn connection_dropped(msg: &str) -> bool {
    let msg = msg.to_ascii_lowercase();
    // ureq reports transport failures as "io: ...". The wording changes
    // ("unexpected end of file", "Peer disconnected"), so the prefix is the check.
    msg.contains("io:")
        || msg.contains("unexpected end of file")
        || msg.contains("connection reset")
        || msg.contains("connection aborted")
        || msg.contains("peer disconnected")
        || msg.contains("incomplete message")
}

pub fn scrub_secrets(message: &str, secret: &str) -> String {
    let mut out = if secret.is_empty() {
        message.to_string()
    } else {
        message.replace(secret, "[redacted]")
    };
    let mut replaced = String::new();
    let mut rest = out.as_str();
    while let Some(idx) = rest.find("Bearer ") {
        replaced.push_str(&rest[..idx]);
        replaced.push_str("Bearer [redacted]");
        let after = &rest[idx + "Bearer ".len()..];
        let skip = after
            .find(|c: char| c.is_whitespace() || c == '"' || c == '\'')
            .unwrap_or(after.len());
        rest = &after[skip..];
    }
    replaced.push_str(rest);
    if !replaced.is_empty() {
        out = replaced;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_request_reports_the_gateway_reason() {
        assert_eq!(status_message(400, ""), "LLM HTTP status 400");
        assert_eq!(
            status_message(400, "{\"error\":\n  \"bad   request\"}"),
            "LLM HTTP status 400: {\"error\": \"bad request\"}"
        );
        assert_eq!(
            status_message(502, &"x".repeat(500)).len(),
            "LLM HTTP status 502: ".len() + 200
        );
    }
    use crate::translate::TranslateOptions;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};
    use std::thread;

    /// A server that drops its first N connections, then answers every
    /// request with a normal chat reply. Counts accepted connections.
    fn flaky_server(drop_first: usize) -> (String, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let accepted = Arc::new(AtomicUsize::new(0));
        let counter = accepted.clone();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let n = counter.fetch_add(1, Ordering::SeqCst);
                thread::spawn(move || {
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let _ = read_request(&mut stream);
                    if n < drop_first {
                        return;
                    }
                    let body = r#"{"choices":[{"message":{"content":"pong"}}]}"#;
                    let resp = format!(
                        "HTTP/1.1 200 OK
Content-Type: application/json
Content-Length: {}
Connection: close

{body}",
                        body.len()
                    );
                    let _ = stream.write_all(resp.as_bytes());
                });
            }
        });
        (format!("http://127.0.0.1:{port}/v1"), accepted)
    }

    fn client_for(base: &str, timeout_secs: u64) -> LlmTranslator {
        let opts = TranslateOptions {
            base_url: Some(base.to_string()),
            timeout_secs,
            ..TranslateOptions::default()
        };
        LlmTranslator::with_key(&opts, "k").unwrap()
    }

    #[test]
    fn the_connect_timeout_is_short_and_bounded_by_the_request_timeout() {
        assert_eq!(connect_timeout_for(Duration::from_secs(60)), Duration::from_secs(15));
        assert_eq!(connect_timeout_for(Duration::from_secs(5)), Duration::from_secs(5));
    }

    #[test]
    fn a_stalled_tcp_connect_fails_at_the_short_connect_timeout() {
        // 192.0.2.0/24 is TEST-NET-1: SYNs are dropped, so the connect stalls.
        let client = client_for("http://192.0.2.1:9/v1", 60);
        let started = Instant::now();
        let err = client.complete_once("sys", "user").unwrap_err();
        let elapsed = started.elapsed();
        assert!(transport_outage(&err.to_string()), "{err}");
        assert!(
            elapsed >= Duration::from_secs(14) && elapsed < Duration::from_secs(30),
            "connect should fail near 15s, not the 60s request timeout: {elapsed:?} ({err})"
        );
    }

    #[test]
    fn only_connect_and_network_failures_count_as_an_outage() {
        for msg in [
            "timeout: tcp connect",
            "timeout: resolve",
            "connection failed",
            "host not found",
            "io: Connection refused (os error 111)",
            "io: unexpected end of file",
        ] {
            assert!(transport_outage(msg), "{msg}");
        }
        for msg in [
            "timeout: connect",
            "timeout: global",
            "timeout: receive response",
            "timeout: segment",
            "LLM HTTP status 503",
            "invalid translation JSON",
            "LLM reply too long for its source (finish_reason length)",
        ] {
            assert!(!transport_outage(msg), "{msg}");
        }
    }

    #[test]
    fn the_breaker_cools_down_after_three_failures_backs_off_and_resets() {
        let mut breaker = ConnectBreaker::default();
        let t0 = Instant::now();
        breaker.note(true, t0);
        breaker.note(false, t0); // any server reply resets the run
        breaker.note(true, t0);
        breaker.note(true, t0);
        assert!(breaker.remaining(t0).is_none());
        breaker.note(true, t0);
        assert_eq!(breaker.remaining(t0), Some(Duration::from_secs(2)));
        let t1 = t0 + Duration::from_secs(2);
        assert!(breaker.remaining(t1).is_none());
        for _ in 0..3 {
            breaker.note(true, t1);
        }
        assert_eq!(breaker.remaining(t1), Some(Duration::from_secs(4)));
        let mut t = t1 + Duration::from_secs(4);
        for expect in [8, 15, 15] {
            for _ in 0..3 {
                breaker.note(true, t);
            }
            assert_eq!(breaker.remaining(t), Some(Duration::from_secs(expect)));
            t += Duration::from_secs(expect);
        }
        breaker.note(false, t);
        assert!(breaker.remaining(t).is_none());
        for _ in 0..3 {
            breaker.note(true, t);
        }
        assert_eq!(breaker.remaining(t), Some(Duration::from_secs(2)));
    }

    #[test]
    fn consecutive_connect_failures_pause_every_worker_until_a_reply_resets() {
        let (base, accepted) = flaky_server(3);
        let client = Arc::new(client_for(&base, 20));
        // Three workers fail to get a reply at the same time.
        thread::scope(|scope| {
            for i in 0..3 {
                let client = client.clone();
                scope.spawn(move || {
                    let err = client.complete_once("sys", &format!("user {i}")).unwrap_err();
                    assert!(transport_outage(&err.to_string()), "{err}");
                    client.note_network(true);
                });
            }
        });
        assert_eq!(accepted.load(Ordering::SeqCst), 3);
        // The shared cooldown holds the next call, from any thread, for ~2s.
        let started = Instant::now();
        let reply = client.complete("sys", "after cooldown").unwrap();
        let waited = started.elapsed();
        assert_eq!(reply, "pong");
        assert!(
            waited >= Duration::from_millis(1800) && waited < Duration::from_secs(10),
            "expected a ~2s shared cooldown, waited {waited:?}"
        );
        // The success reset the breaker: two more drops do not pause.
        let (base, _) = flaky_server(usize::MAX);
        let fresh = client_for(&base, 20);
        for i in 0..2 {
            assert!(fresh.complete_once("sys", &format!("drop {i}")).is_err());
            fresh.note_network(true);
        }
        let started = Instant::now();
        fresh.wait_for_network();
        assert!(started.elapsed() < Duration::from_millis(500));
    }

    #[test]
    fn a_peer_disconnect_counts_as_a_dropped_connection() {
        assert!(connection_dropped("io: Peer disconnected"));
        assert!(connection_dropped("io: unexpected end of file"));
        assert!(!connection_dropped("LLM HTTP status 401"));
    }

    #[test]
    fn an_expired_segment_budget_skips_another_attempt() {
        let translator =
            LlmTranslator::with_key(&TranslateOptions::default(), "test-key").expect("translator");
        translator.arm_segment_budget(Duration::from_secs(0));
        let err = translator
            .complete("system", "segment-budget-probe")
            .expect_err("budget");
        assert!(err.to_string().contains("timeout: segment"), "{err}");
        translator.clear_segment_budget();
        assert!(!translator.segment_budget_expired());
    }

    #[test]
    fn a_timeout_is_retried_and_a_client_error_is_not() {
        assert!(request_retryable(&Error::Translate(
            "timeout: global".into()
        )));
        assert!(request_retryable(&Error::Translate(
            "LLM HTTP status 503".into()
        )));
        assert!(!request_retryable(&Error::Translate(
            "LLM HTTP status 401".into()
        )));
        assert!(request_retryable(&Error::Translate(
            "LLM HTTP status 400".into()
        )));
    }

    fn read_request(stream: &mut std::net::TcpStream) -> String {
        let mut buf = Vec::new();
        let mut tmp = [0u8; 4096];
        loop {
            let n = stream.read(&mut tmp).unwrap_or(0);
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&tmp[..n]);
            if let Some(header_end) = find_subsequence(&buf, b"\r\n\r\n") {
                let headers = String::from_utf8_lossy(&buf[..header_end]);
                let length = content_length(&headers);
                if buf.len() >= header_end + 4 + length {
                    break;
                }
            }
            if buf.len() > 2_000_000 {
                break;
            }
        }
        String::from_utf8_lossy(&buf).into_owned()
    }

    fn find_subsequence(hay: &[u8], needle: &[u8]) -> Option<usize> {
        hay.windows(needle.len()).position(|w| w == needle)
    }

    fn content_length(headers: &str) -> usize {
        headers
            .lines()
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                if name.eq_ignore_ascii_case("content-length") {
                    value.trim().parse().ok()
                } else {
                    None
                }
            })
            .unwrap_or(0)
    }

    struct Mock {
        body: Arc<Mutex<String>>,
        base: String,
    }

    impl Mock {
        fn start(status: u16, response_body: String) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            let body = Arc::new(Mutex::new(String::new()));
            let captured = body.clone();
            thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                let req = read_request(&mut stream);
                *captured.lock().unwrap() = req.clone();
                let resp = format!(
                    "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response_body}",
                    response_body.len()
                );
                let _ = stream.write_all(resp.as_bytes());
            });
            Self {
                body,
                base: format!("http://127.0.0.1:{port}/v1"),
            }
        }
    }

    #[test]
    fn posts_model_auto_and_reads_message_content_only() {
        let response = r#"{"choices":[{"message":{"reasoning_content":"hidden","content":"{\"translations\":[{\"id\":0,\"text\":\"pong\"}]}"}}],"completion_thinking_tokens":3}"#;
        let mock = Mock::start(200, response.into());
        let opts = TranslateOptions {
            base_url: Some(mock.base.clone()),
            ..TranslateOptions::default()
        };
        let client = LlmTranslator::with_key(&opts, "test-key-not-real").unwrap();
        assert_eq!(client.model(), "auto");
        let text = client.complete("sys", "user").unwrap();
        assert!(text.contains("pong"));
        assert!(!text.contains("hidden"));
        let captured = mock.body.lock().unwrap().clone();
        let json_start = captured.find("\r\n\r\n").unwrap() + 4;
        let posted: Value = serde_json::from_str(&captured[json_start..]).unwrap();
        assert_eq!(posted["model"], "auto");
        assert_eq!(posted["temperature"], 0.0);
        assert_eq!(posted["max_tokens"], 512);
        let lower = captured.to_ascii_lowercase();
        assert!(
            lower.contains("authorization: bearer test-key-not-real"),
            "request headers: {}",
            captured.lines().take(12).collect::<Vec<_>>().join(" | ")
        );
        assert!(captured.contains("/v1/chat/completions"));
        let debug = format!("{client:?}");
        assert!(debug.contains("redacted"));
        assert!(!debug.contains("test-key-not-real"));
    }

    #[test]
    fn a_reply_cut_at_the_token_cap_is_a_recoverable_error() {
        let response = r#"{"choices":[{"finish_reason":"length","message":{"content":"{\"translations\":[{\"id\":0,\"text\":\"runaway"}}]}"#;
        let mock = Mock::start(200, response.into());
        let opts = TranslateOptions {
            base_url: Some(mock.base.clone()),
            ..TranslateOptions::default()
        };
        let client = LlmTranslator::with_key(&opts, "test-key-not-real").unwrap();
        let err = client.complete("sys", "user").unwrap_err();
        assert!(err.to_string().contains("reply too long"), "{err}");
    }

    #[test]
    fn a_label_whose_thinking_spends_two_caps_gets_a_large_third_cap() {
        let thinking = r#"{"choices":[{"finish_reason":"length","message":{"content":""}}],"usage":{"completion_tokens":512,"completion_tokens_details":{"reasoning_tokens":512}}}"#;
        let answer = r#"{"choices":[{"message":{"content":"ok"}}]}"#;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let caps = Arc::new(Mutex::new(Vec::new()));
        let seen = caps.clone();
        thread::spawn(move || {
            for reply in [thinking, thinking, answer] {
                let (mut stream, _) = listener.accept().unwrap();
                let req = read_request(&mut stream);
                let start = req.find("\r\n\r\n").unwrap() + 4;
                let posted: Value = serde_json::from_str(&req[start..]).unwrap();
                seen.lock()
                    .unwrap()
                    .push(posted["max_tokens"].as_u64().unwrap());
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                    reply.len()
                );
                let _ = stream.write_all(resp.as_bytes());
            }
        });
        let opts = TranslateOptions {
            base_url: Some(format!("http://127.0.0.1:{port}/v1")),
            ..TranslateOptions::default()
        };
        let client = LlmTranslator::with_key(&opts, "test-key-not-real").unwrap();
        assert_eq!(client.complete("sys", "17").unwrap(), "ok");
        assert_eq!(*caps.lock().unwrap(), vec![512, 2048, 8192]);
    }

    #[test]
    fn the_reply_cap_follows_the_source_length() {
        assert_eq!(reply_token_cap("short"), 512);
        assert_eq!(reply_token_cap(&"a".repeat(4000)), 3000);
        assert_eq!(reply_token_cap(&"a".repeat(100_000)), 4096);
    }

    #[test]
    fn explicit_model_overrides_the_default() {
        let response = r#"{"choices":[{"message":{"content":"ok"}}]}"#;
        let mock = Mock::start(200, response.into());
        let opts = TranslateOptions {
            base_url: Some(mock.base),
            model: Some("official-high".into()),
            ..TranslateOptions::default()
        };
        let client = LlmTranslator::with_key(&opts, "k").unwrap();
        let _ = client.complete("s", "u").unwrap();
        let captured = mock.body.lock().unwrap().clone();
        let json_start = captured.find("\r\n\r\n").unwrap() + 4;
        let posted: Value = serde_json::from_str(&captured[json_start..]).unwrap();
        assert_eq!(posted["model"], "official-high");
    }

    #[test]
    fn empty_content_is_an_error() {
        let response =
            r#"{"choices":[{"message":{"content":"","reasoning_content":"only thinking"}}]}"#;
        let mock = Mock::start(200, response.into());
        let opts = TranslateOptions {
            base_url: Some(mock.base),
            ..TranslateOptions::default()
        };
        let client = LlmTranslator::with_key(&opts, "k").unwrap();
        let err = client.complete("s", "u").unwrap_err();
        assert!(err.to_string().contains("empty message.content"));
    }

    #[test]
    fn scrub_removes_bearer_and_secret() {
        let msg = "failed Bearer sk-secret more sk-secret";
        let cleaned = scrub_secrets(msg, "sk-secret");
        assert!(!cleaned.contains("sk-secret"));
        assert!(cleaned.contains("Bearer [redacted]"));
    }

    #[test]
    fn an_identical_prompt_does_not_open_a_second_connection() {
        let response = r#"{"choices":[{"message":{"content":"cached-reply"}}]}"#;
        let mock = Mock::start(200, response.into());
        let opts = TranslateOptions {
            base_url: Some(mock.base.clone()),
            timeout_secs: 2,
            ..TranslateOptions::default()
        };
        let client = LlmTranslator::with_key(&opts, "k").unwrap();
        assert_eq!(client.complete("sys", "same").unwrap(), "cached-reply");
        assert_eq!(client.complete("sys", "same").unwrap(), "cached-reply");
        let captured = mock.body.lock().unwrap().clone();
        assert_eq!(captured.matches("chat/completions").count(), 1);
    }

    /// Accept every retry. One mode never writes a response. The other writes
    /// headers and trickles the body. A client that gives up must not close
    /// the listener, or the next attempt fails with connection refused
    /// instead of the deadline.
    fn stall_server(trickle: bool) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        thread::spawn(move || loop {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                let _ = read_request(&mut stream);
                if !trickle {
                    loop {
                        thread::sleep(std::time::Duration::from_secs(30));
                    }
                }
                let _ = stream.write_all(
                        b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 100000\r\nConnection: close\r\n\r\n",
                    );
                loop {
                    thread::sleep(std::time::Duration::from_millis(200));
                    if stream.write_all(b" ").is_err() {
                        break;
                    }
                }
            });
        });
        format!("http://127.0.0.1:{port}/v1")
    }

    fn assert_deadline(trickle: bool) {
        let base = stall_server(trickle);
        let opts = TranslateOptions {
            base_url: Some(base),
            timeout_secs: 1,
            ..TranslateOptions::default()
        };
        let client = LlmTranslator::with_key(&opts, "k").unwrap();
        let started = std::time::Instant::now();
        let err = client.complete("sys", "user").unwrap_err();
        let elapsed = started.elapsed();
        let msg = err.to_string();
        assert!(
            msg.to_ascii_lowercase().contains("timeout"),
            "stall should be a timeout, got {msg}"
        );
        // Four attempts at 1s, plus backoff 2+4+8. A missing deadline sits here
        // until the test harness kills it.
        assert!(
            elapsed < std::time::Duration::from_secs(20),
            "deadline missed: {elapsed:?} ({msg})"
        );
    }

    #[test]
    fn a_server_that_accepts_and_never_responds_hits_the_deadline() {
        assert_deadline(false);
    }

    #[test]
    fn a_server_that_trickles_the_body_hits_the_deadline() {
        assert_deadline(true);
    }
}

#[cfg(test)]
mod call_timeout_tests {
    use super::*;

    #[test]
    fn a_reply_cut_short_by_thinking_is_not_a_runaway() {
        let thinking = serde_json::json!({"usage": {"completion_tokens": 503,
            "completion_tokens_details": {"reasoning_tokens": 475}}});
        let runaway = serde_json::json!({"usage": {"completion_tokens": 512,
            "completion_tokens_details": {"reasoning_tokens": 0}}});
        assert!(reasoning_spent_cap(&thinking));
        assert!(!reasoning_spent_cap(&runaway));
    }

    #[test]
    fn a_longer_retry_budget_lengthens_each_call() {
        let base = Duration::from_secs(60);
        assert_eq!(call_timeout_for(base, Duration::from_secs(120)), base);
        assert_eq!(
            call_timeout_for(base, Duration::from_secs(360)),
            Duration::from_secs(180)
        );
        assert_eq!(call_timeout_for(base, Duration::from_secs(10)), base);
    }
}

#[cfg(test)]
mod env_tests {
    use super::*;
    use std::collections::HashMap;

    fn env(pairs: &[(&str, &str)]) -> LlmEnv {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        LlmEnv::from_lookup(|name| map.get(name).cloned())
    }

    #[test]
    fn openai_variables_are_used_when_no_rpt_variable_is_set() {
        let e = env(&[
            ("OPENAI_API_KEY", "dummy-openai"),
            ("OPENAI_BASE_URL", "http://127.0.0.1:9/v1"),
            ("OPENAI_MODEL", "dummy-model"),
        ]);
        assert_eq!(e.source, LlmEnvSource::OpenAi);
        assert_eq!(e.base_url.as_deref(), Some("http://127.0.0.1:9/v1"));
        assert_eq!(e.model.as_deref(), Some("dummy-model"));
        assert_eq!(
            e.require(&TranslateOptions::default()).unwrap(),
            "dummy-openai"
        );
    }

    #[test]
    fn any_rpt_variable_keeps_the_rpt_group_and_ignores_openai() {
        let e = env(&[
            ("RPT_LLM_MODEL", "rpt-model"),
            ("OPENAI_API_KEY", "dummy-openai"),
            ("OPENAI_BASE_URL", "http://127.0.0.1:9/v1"),
        ]);
        assert_eq!(e.source, LlmEnvSource::Rpt);
        assert_eq!(e.base_url, None);
        let err = e
            .require(&TranslateOptions::default())
            .unwrap_err()
            .to_string();
        assert!(err.contains("RPT_LLM_API_KEY is not set"), "{err}");
        assert!(!err.contains("dummy-openai"), "{err}");
    }

    #[test]
    fn blank_values_count_as_unset() {
        let e = env(&[("RPT_LLM_API_KEY", "  "), ("OPENAI_API_KEY", " dummy ")]);
        assert_eq!(e.source, LlmEnvSource::OpenAi);
        assert_eq!(e.api_key.as_deref(), Some("dummy"));
        assert!(!env(&[]).is_configured());
        assert_eq!(env(&[]).source, LlmEnvSource::Rpt);
    }

    #[test]
    fn missing_openai_values_name_the_variable_without_the_key() {
        let opts = TranslateOptions::default();
        let err = env(&[("OPENAI_BASE_URL", "http://x/v1"), ("OPENAI_MODEL", "m")])
            .require(&opts)
            .unwrap_err()
            .to_string();
        assert!(err.contains("OPENAI_API_KEY is not set"), "{err}");
        let err = env(&[("OPENAI_API_KEY", "dummy-secret"), ("OPENAI_MODEL", "m")])
            .require(&opts)
            .unwrap_err()
            .to_string();
        assert!(err.contains("OPENAI_BASE_URL is not set"), "{err}");
        assert!(!err.contains("dummy-secret"), "{err}");
        let err = env(&[
            ("OPENAI_API_KEY", "dummy-secret"),
            ("OPENAI_BASE_URL", "http://x/v1"),
        ])
        .require(&opts)
        .unwrap_err()
        .to_string();
        assert!(err.contains("OPENAI_MODEL is not set"), "{err}");
    }

    #[test]
    fn flags_fill_in_for_missing_openai_endpoint_and_model() {
        let opts = TranslateOptions {
            base_url: Some("http://127.0.0.1:9/v1".into()),
            model: Some("flag-model".into()),
            ..TranslateOptions::default()
        };
        let e = env(&[("OPENAI_API_KEY", "dummy")]);
        assert_eq!(e.require(&opts).unwrap(), "dummy");
    }

    #[test]
    fn the_debug_form_hides_the_key() {
        let shown = format!("{:?}", env(&[("OPENAI_API_KEY", "dummy-secret")]));
        assert!(!shown.contains("dummy-secret"), "{shown}");
        assert!(shown.contains("redacted"), "{shown}");
    }
}
