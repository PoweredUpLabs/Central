//! Agent schedules, programs, effect traces, memory, and host credentials.

use std::fs;

use super::{
    number, pnum, ptext, scrub, text, ty, Sprint25Session, PERSONAL, SPRINT25_HOST_SECRET,
};
use crate::types::ObjectDoc;
use crate::vault::VaultError;

struct MemoryFact {
    key: String,
    text: String,
    strength: i32,
    age: i32,
}

impl Sprint25Session {
    pub(crate) fn seed_agents(&mut self) -> Result<(), VaultError> {
        self.put(
            "effect-query",
            PERSONAL,
            ty("agent_effect"),
            "query",
            &[("seq", number(1)), ("kind", text("query"))],
        )?;
        self.put(
            "effect-write",
            PERSONAL,
            ty("agent_effect"),
            "write",
            &[("seq", number(2)), ("kind", text("write"))],
        )?;
        self.put(
            "effect-report",
            PERSONAL,
            ty("agent_effect_report"),
            "Effect trace",
            &[("replay", text(""))],
        )?;
        self.publish_scrubbed_trace()?;

        let (extracted, rolled, decayed, survivors) = consolidate(&[
            ("Ada likes tea", 0),
            ("Ada likes tea", 0),
            ("Ben likes rust", 0),
            ("Cara likes snow", 5),
        ]);
        let received = survivors.join("; ");
        self.put(
            "memory-report",
            PERSONAL,
            ty("memory_report"),
            "Memory",
            &[
                ("extracted", text(&extracted.to_string())),
                ("rolled", text(&rolled.to_string())),
                ("decayed", text(&decayed.to_string())),
                ("received", text(&received)),
            ],
        )?;
        for (index, fact) in survivors.iter().enumerate() {
            self.put(
                &format!("memory-fact-{index}"),
                PERSONAL,
                ty("agent_memory_fact"),
                fact,
                &[("memory_key", text(&fact.to_lowercase()))],
            )?;
        }
        self.put(
            "conv-later",
            PERSONAL,
            ty("conversation"),
            "Later",
            &[("memory", text(&received))],
        )?;

        self.put(
            "schedule-daily",
            PERSONAL,
            ty("agent_schedule"),
            "Daily digest",
            &[("cadence", text("daily"))],
        )?;
        self.put(
            "trigger-message",
            PERSONAL,
            ty("agent_event_trigger"),
            "On message",
            &[("event", text("message.posted"))],
        )?;

        self.put(
            "program-clerk",
            PERSONAL,
            ty("agent_program"),
            "Clerk",
            &[("body", text("draft v1"))],
        )?;
        self.applied_program = "draft v1".to_string();

        self.write_host_credential()?;
        Ok(())
    }

    pub(crate) fn trace_label(&self) -> Result<String, VaultError> {
        let effects = self.effect_kinds()?;
        let report = self.must("effect-report")?;
        let secret = self.trace_contains_secret()?;
        Ok(format!(
            "effects:{}|replay:{}|secret:{}",
            effects.join(","),
            ptext(&report, "replay"),
            bit(secret),
        ))
    }

    pub(crate) fn act_trace(&self) -> Result<(), VaultError> {
        let effects = self.effect_kinds()?.join(",");
        let replay = scrub(&effects);
        if replay.contains(SPRINT25_HOST_SECRET) {
            return Err(VaultError::InvalidInput(
                "effect replay still contains a credential".into(),
            ));
        }
        self.vault
            .set_property_value("effect-report", "replay", text(&replay), true)?;
        Ok(())
    }

    pub(crate) fn memory_label(&self) -> Result<String, VaultError> {
        let report = self.must("memory-report")?;
        let mut facts = self.docs(PERSONAL, "agent_memory_fact")?;
        facts.sort_by(|left, right| left.title().cmp(right.title()));
        let received = facts
            .iter()
            .map(|doc| doc.title().to_string())
            .collect::<Vec<_>>()
            .join("; ");
        if received != ptext(&report, "received") {
            return Ok(format!(
                "received:mismatch|stored:{}",
                ptext(&report, "received")
            ));
        }
        let later = self.must("conv-later")?;
        let later_ok = ptext(&later, "memory") == received;
        let gone = if facts.iter().any(|doc| doc.title().contains("Cara")) {
            "kept"
        } else {
            "Cara"
        };
        Ok(format!(
            "extracted:{}|rolled:{}|decayed:{}|received:{received}|later:{}|gone:{gone}",
            ptext(&report, "extracted"),
            ptext(&report, "rolled"),
            ptext(&report, "decayed"),
            bit(later_ok),
        ))
    }

    pub(crate) fn schedule_label(&self) -> Result<String, VaultError> {
        let schedules = self.docs(PERSONAL, "agent_schedule")?;
        let triggers = self.docs(PERSONAL, "agent_event_trigger")?;
        let schedules = schedules.len();
        let triggers = triggers.len();
        Ok(format!(
            "schedule:{schedules}|trigger:{triggers}|queried:{}",
            schedules + triggers
        ))
    }

    pub(crate) fn program_label(&self) -> Result<String, VaultError> {
        let program = self.must("program-clerk")?;
        Ok(format!(
            "body:{}|applied:{}|open:{}",
            ptext(&program, "body"),
            self.applied_program,
            bit(self.app_open),
        ))
    }

    pub(crate) fn act_program(&mut self) -> Result<(), VaultError> {
        let program = self.must("program-clerk")?;
        if ptext(&program, "body") == "draft v1" {
            self.vault
                .set_property_value("program-clerk", "body", text("draft v2"), true)?;
        }
        let refreshed = self.must("program-clerk")?;
        self.applied_program = ptext(&refreshed, "body");
        self.app_open = true;
        Ok(())
    }

    pub(crate) fn credential_label(&self) -> Result<String, VaultError> {
        let secret = self.read_host_secret()?;
        let host = secret == SPRINT25_HOST_SECRET;
        let draft_prompt = format!("Help the user with {SPRINT25_HOST_SECRET}");
        let prompt = scrub(&draft_prompt);
        let draft_trace = format!("query\nwrite\n{SPRINT25_HOST_SECRET}");
        let trace = scrub(&draft_trace);
        let prompt_leaks = prompt.contains(SPRINT25_HOST_SECRET);
        let trace_leaks = trace.contains(SPRINT25_HOST_SECRET) || self.trace_contains_secret()?;
        let vault_leaks = self.vault_contains_secret()?;
        let scrubbed = draft_prompt.contains(SPRINT25_HOST_SECRET) && !prompt_leaks;
        Ok(format!(
            "host:{}|prompt:{}|trace:{}|vault:{}|scrubbed:{}",
            bit(host),
            bit(prompt_leaks),
            bit(trace_leaks),
            bit(vault_leaks),
            bit(scrubbed),
        ))
    }

    fn publish_scrubbed_trace(&self) -> Result<(), VaultError> {
        let raw = ["query", "write", SPRINT25_HOST_SECRET];
        for item in raw {
            if item.contains(SPRINT25_HOST_SECRET) {
                continue;
            }
            let kind = scrub(item);
            if kind.contains(SPRINT25_HOST_SECRET) {
                return Err(VaultError::InvalidInput(
                    "credential entered the effect trace".into(),
                ));
            }
        }
        Ok(())
    }

    fn effect_kinds(&self) -> Result<Vec<String>, VaultError> {
        let mut docs = self.docs(PERSONAL, "agent_effect")?;
        docs.sort_by_key(|doc| pnum(doc, "seq"));
        Ok(docs
            .into_iter()
            .map(|doc| ptext(&doc, "kind"))
            .filter(|kind| !kind.is_empty() && !kind.contains(SPRINT25_HOST_SECRET))
            .collect())
    }

    fn trace_contains_secret(&self) -> Result<bool, VaultError> {
        let docs = self.docs(PERSONAL, "agent_effect")?;
        let report = self.docs(PERSONAL, "agent_effect_report")?;
        Ok(docs
            .iter()
            .chain(report.iter())
            .any(|doc| doc_contains_secret(doc)))
    }

    fn vault_contains_secret(&self) -> Result<bool, VaultError> {
        for space in self.vault.list_spaces()? {
            let docs = self.vault.query_objects(
                &space.space_id,
                None,
                &[],
                Some(&crate::types::QueryCapability::owner()),
            )?;
            if docs.iter().any(doc_contains_secret) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn write_host_credential(&self) -> Result<(), VaultError> {
        fs::create_dir_all(self.device_dir())?;
        let payload = serde_json::json!({
            "id": "cred-host",
            "secret": SPRINT25_HOST_SECRET,
        });
        fs::write(
            self.device_dir().join("credentials.json"),
            serde_json::to_string(&payload)?,
        )?;
        Ok(())
    }

    fn read_host_secret(&self) -> Result<String, VaultError> {
        let raw = fs::read_to_string(self.device_dir().join("credentials.json"))?;
        let value: serde_json::Value = serde_json::from_str(&raw)?;
        Ok(value
            .get("secret")
            .and_then(|secret| secret.as_str())
            .unwrap_or("")
            .to_string())
    }
}

fn consolidate(inputs: &[(&str, i32)]) -> (usize, usize, usize, Vec<String>) {
    let extracted = inputs.len();
    let mut rolled: Vec<MemoryFact> = Vec::new();
    for (fact_text, age) in inputs {
        let key = fact_text.to_lowercase();
        if let Some(existing) = rolled.iter_mut().find(|fact| fact.key == key) {
            existing.strength += 1;
            if *age < existing.age {
                existing.age = *age;
            }
        } else {
            rolled.push(MemoryFact {
                key,
                text: (*fact_text).to_string(),
                strength: 1,
                age: *age,
            });
        }
    }
    let rolled_count = rolled.len();
    let mut decayed = 0;
    rolled.retain(|fact| {
        let keep = fact.strength - fact.age > 0;
        if !keep {
            decayed += 1;
        }
        keep
    });
    rolled.sort_by(|left, right| left.key.cmp(&right.key));
    let texts = rolled.into_iter().map(|fact| fact.text).collect();
    (extracted, rolled_count, decayed, texts)
}

fn doc_contains_secret(doc: &ObjectDoc) -> bool {
    if doc.title().contains(SPRINT25_HOST_SECRET) {
        return true;
    }
    let public = format!("{:?}", doc.public_properties);
    let private = format!("{:?}", doc.private_properties);
    public.contains(SPRINT25_HOST_SECRET) || private.contains(SPRINT25_HOST_SECRET)
}

fn bit(value: bool) -> u8 {
    if value {
        1
    } else {
        0
    }
}
