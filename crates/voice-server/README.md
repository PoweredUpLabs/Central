# voice-server

Thin binary around `voice-core`. Serves an OpenAI-Realtime-compatible
WebSocket at `/v1/realtime` for **hermes-talk** with `TALK_PROVIDER=local`.

```sh
cp crates/voice-server/.env.example .env   # edit, then export
cargo run -p voice-server --features whisper
# hermes-talk:
TALK_PROVIDER=local hermes talk            # TALK_LOCAL_URL defaults to ws://127.0.0.1:8765/v1/realtime
```

Without `--features whisper` the server still runs, but audio turns fail with
`conversation.item.input_audio_transcription.failed` (text items and
`response.create` work). Whisper needs cmake and a C++ toolchain.

## Protocol

One session per WebSocket. Audio is base64 24 kHz mono PCM16 in both
directions; other formats are rejected with `unsupported_audio_format`.

| Client event | Handling |
|---|---|
| `session.update` | `instructions`, voice, output modalities, `turn_detection` (`server_vad` or `null`); GA and beta shapes |
| `input_audio_buffer.append` | resample → VAD → turn end after `silence_duration_ms` |
| `input_audio_buffer.commit` / `.clear` | manual turn end / drop buffered audio |
| `conversation.item.create` / `.truncate` / `.delete` | text messages into the conversation |
| `response.create` / `response.cancel` | start / cancel a reply (`instructions`, `output_modalities`, `conversation: "none"`, `input`) |

Server events: `session.created/updated`, `input_audio_buffer.speech_started/
speech_stopped/committed/cleared`, `conversation.item.added`,
`conversation.item.input_audio_transcription.completed/failed`,
`response.created`, `response.output_item.added/done`,
`response.content_part.added/done`, `response.output_audio.delta/done`,
`response.output_audio_transcript.delta/done` (or `response.output_text.*`
for text-only replies), `response.done`, `error`. Set
`VOICE_EVENT_DIALECT=beta` for the beta names (`response.audio.delta`, …).

Barge-in: user speech longer than `BARGE_IN_MS` (200 ms) during a reply
cancels it (`response.done` with `status: cancelled`,
`reason: turn_detected`). Output is paced to real time with
`OUTPUT_PACE_LEAD_MS` of lead, so unsent audio is dropped, not flushed to the
client.

Not implemented: function calling / tools, `semantic_vad`, non-PCM16 audio.

## Dewey codes

- `VC.LX.AG.010.001` — `/v1/realtime` WebSocket server (`lib.rs`, `connection.rs`, `protocol.rs`)
- `VC.LX.AG.010.002` — hermes-talk binding, `TALK_PROVIDER=local` (`config.rs`)

See [`../README.md`](../README.md) for the full address list.
