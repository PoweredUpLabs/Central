//! `central-node agent ask` client (#145 Part B).

use ed25519_dalek::{Signer, SigningKey};
use server_node::{AgentAskHttpRequest, NodeError};

pub fn run_agent_ask(args: &[String]) -> Result<(), NodeError> {
    let parsed = parse_agent_ask_args(args)?;
    let challenge = fetch_challenge(&parsed.base_url)?;
    let signature = parsed.signing.sign(&challenge.nonce);
    let url = format!("{}/v1/agent/ask", parsed.base_url.trim_end_matches('/'));
    let response = ureq::post(&url)
        .set("content-type", "application/json")
        .set("x-central-account", &parsed.account_hex)
        .set("x-central-device-cert", &parsed.device_cert_hex)
        .set("x-central-challenge", &hex::encode(challenge.nonce))
        .set("x-central-signature", &hex::encode(signature.to_bytes()))
        .send_json(AgentAskHttpRequest {
            agent: parsed.agent,
            question: parsed.question,
        })
        .map_err(|e| NodeError::Config(e.to_string()))?;
    if response.status() / 100 != 2 {
        let body = response.into_string().unwrap_or_default();
        return Err(NodeError::Config(format!("ask failed: {body}")));
    }
    let body: server_node::AgentAskHttpResponse = response
        .into_json()
        .map_err(|e| NodeError::Config(e.to_string()))?;
    println!("{}", body.answer);
    Ok(())
}

struct Challenge {
    nonce: [u8; 32],
}

struct ParsedAsk {
    base_url: String,
    account_hex: String,
    device_cert_hex: String,
    signing: SigningKey,
    agent: String,
    question: String,
}

fn fetch_challenge(base_url: &str) -> Result<Challenge, NodeError> {
    let url = format!("{}/api/v1/auth/challenge", base_url.trim_end_matches('/'));
    let response = ureq::get(&url)
        .call()
        .map_err(|e| NodeError::Config(e.to_string()))?;
    let value: serde_json::Value = response
        .into_json()
        .map_err(|e| NodeError::Config(e.to_string()))?;
    let nonce_hex = value
        .get("nonce")
        .and_then(|v| v.as_str())
        .ok_or_else(|| NodeError::Config("challenge missing nonce".into()))?;
    Ok(Challenge {
        nonce: parse_hex32(nonce_hex)?,
    })
}

fn parse_agent_ask_args(args: &[String]) -> Result<ParsedAsk, NodeError> {
    let mut base_url = String::from("http://127.0.0.1:4747");
    let mut account_hex = String::new();
    let mut device_cert_hex = String::new();
    let mut device_key_hex = String::new();
    let mut agent = String::new();
    let mut question = String::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--node" => {
                i += 1;
                base_url = args
                    .get(i)
                    .ok_or_else(|| NodeError::Config("--node needs URL".into()))?
                    .clone();
            }
            "--account" => {
                i += 1;
                account_hex = args
                    .get(i)
                    .ok_or_else(|| NodeError::Config("--account needs hex".into()))?
                    .clone();
            }
            "--device-cert" => {
                i += 1;
                device_cert_hex = args
                    .get(i)
                    .ok_or_else(|| NodeError::Config("--device-cert needs hex".into()))?
                    .clone();
            }
            "--device-key" => {
                i += 1;
                device_key_hex = args
                    .get(i)
                    .ok_or_else(|| NodeError::Config("--device-key needs hex".into()))?
                    .clone();
            }
            "--agent" => {
                i += 1;
                agent = args
                    .get(i)
                    .ok_or_else(|| NodeError::Config("--agent needs a name".into()))?
                    .clone();
                if i + 1 < args.len() {
                    question = args[i + 1..].join(" ");
                    break;
                }
            }
            other => {
                return Err(NodeError::Config(format!("unknown flag: {other}")));
            }
        }
        i += 1;
    }
    if account_hex.is_empty() || device_cert_hex.is_empty() || device_key_hex.is_empty() {
        return Err(NodeError::Config(
            "agent ask needs --account, --device-cert, --device-key, --agent, and a question"
                .into(),
        ));
    }
    if agent.is_empty() || question.trim().is_empty() {
        return Err(NodeError::Config(
            "agent ask needs --agent <name> \"<question>\"".into(),
        ));
    }
    let key_bytes = hex::decode(&device_key_hex).map_err(|e| NodeError::Config(e.to_string()))?;
    let key_arr: [u8; 32] = key_bytes
        .as_slice()
        .try_into()
        .map_err(|_| NodeError::Config("device key must be 32 bytes".into()))?;
    Ok(ParsedAsk {
        base_url,
        account_hex,
        device_cert_hex,
        signing: SigningKey::from_bytes(&key_arr),
        agent,
        question,
    })
}

fn parse_hex32(s: &str) -> Result<[u8; 32], NodeError> {
    let bytes = hex::decode(s).map_err(|e| NodeError::Config(e.to_string()))?;
    bytes
        .as_slice()
        .try_into()
        .map_err(|_| NodeError::Config("expected 32-byte hex".into()))
}
