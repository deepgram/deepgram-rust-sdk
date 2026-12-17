# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.16.0](https://github.com/deepgram/deepgram-rust-sdk/compare/0.15.0...0.16.0) (2026-12-17)


### ⚠ BREAKING CHANGES

* **tls:** Applications that disable default features must enable `reqwest-rustls` or `reqwest-no-provider`. Applications using `reqwest-no-provider` must install a Rustls crypto provider before constructing `Deepgram`.

### Added

* **tls:** allow selecting reqwest Rustls provider ([#162](https://github.com/deepgram/deepgram-rust-sdk/issues/162)) ([b71a379](https://github.com/deepgram/deepgram-rust-sdk/commit/b71a379e0f8a7b689d1053b127f664b2cc09d1b2))
* **flux:** add versioned Flux STT models, Connected model_info and per-word language ([#222](https://github.com/deepgram/deepgram-rust-sdk/issues/222)) ([25bf83d](https://github.com/deepgram/deepgram-rust-sdk/commit/25bf83deff9de1e8074141ff0c1ac8fe6c72067e))


### Fixed

* **listen:** deliver Flux STT responses that arrive after the audio stream ends ([#198](https://github.com/deepgram/deepgram-rust-sdk/issues/198)) ([acab039](https://github.com/deepgram/deepgram-rust-sdk/commit/acab03981ecaaea2d4fcdfb740958ad18c944e0b))

## [0.15.0](https://github.com/deepgram/deepgram-rust-sdk/compare/0.14.0...0.15.0) (2026-11-20)


### ⚠ BREAKING CHANGES

* **listen:** Abnormal Listen V1 peer closes now reach `receive()` as `DeepgramError::WebsocketClose` instead of ending silently. A failed automatic Pong reply also ends the session with one error. Continue to treat code-1000 closes as clean end-of-stream, and handle `Err` items from `receive()` as terminal transport failures.
* **agent:** `__customFromThinkProvider` frames now arrive as `AgentResponse::CustomFromThinkProvider` instead of `AgentResponse::Unknown`. Update raw-event handlers to match the typed variant. Frames missing required `content` now return a deserialization error instead of being preserved as `Unknown`.

### Added

* **agent:** add custom Think provider messages ([#207](https://github.com/deepgram/deepgram-rust-sdk/issues/207)) — Send arbitrary JSON to an application-owned custom Think provider and receive typed provider responses. ([4ae069e](https://github.com/deepgram/deepgram-rust-sdk/commit/4ae069e4a80abebdd1292261926c3c00b4fe52d1))
* **agent:** add Deepgram Think and Think Live ([#206](https://github.com/deepgram/deepgram-rust-sdk/issues/206)) — Configure typed Think and Think Live providers, apply live settings updates and dynamic filler phrases, and handle their server events. ([4b155ca](https://github.com/deepgram/deepgram-rust-sdk/commit/4b155cadc09bec2dd1c18afd57c10053304dba07))
* **agent:** add multilingual Flux TTS models ([#210](https://github.com/deepgram/deepgram-rust-sdk/issues/210)) — Use every currently documented multilingual Flux TTS model as a named Voice Agent settings variant. ([7116ca7](https://github.com/deepgram/deepgram-rust-sdk/commit/7116ca7a7a253cca304cef7422036543a056f96b))
* **listen:** add current transcription options and metadata ([#209](https://github.com/deepgram/deepgram-rust-sdk/issues/209)) — Configure `diarize_model`, `redact_usage`, `mip_opt_out`, and repeated `extra` values, and read documented metadata and alternative-analysis fields. ([bcd632c](https://github.com/deepgram/deepgram-rust-sdk/commit/bcd632cb6eab3cad62df6aed573a0b5bc93ca6ea))
* **manage:** add Voice Agent REST management ([#205](https://github.com/deepgram/deepgram-rust-sdk/issues/205)) — Manage saved Voice Agent configurations and template variables, discover Think models, and convert a saved configuration into a live-session reference. ([0968ce0](https://github.com/deepgram/deepgram-rust-sdk/commit/0968ce0100e6b84d85b4a012225fb09550542183))
* **manage:** complete billing, invitations, and usage endpoints ([#204](https://github.com/deepgram/deepgram-rust-sdk/issues/204)) — Query billing breakdowns, fields, and purchases; manage invitations; filter usage records and breakdowns; and leave a project through `dg.projects()`. ([deb21a8](https://github.com/deepgram/deepgram-rust-sdk/commit/deb21a8ffbf1d944e3ad9dbb4c8e294651e1b41a))
* **transport:** add custom streaming transport factory ([#213](https://github.com/deepgram/deepgram-rust-sdk/issues/213)) — Supply an application-owned transport factory across all five streaming surfaces while retaining control of TLS, handshake, and reconnect behavior. ([8fe099d](https://github.com/deepgram/deepgram-rust-sdk/commit/8fe099d1d7b9b3ab5b7e6bae07725aedc550eece))

### Migration guides

* [v0.14 to v0.15](docs/Migrating-v0.14-to-v0.15.md) covers the new Listen V1 terminal-error behavior and typed custom Think-provider events.
* [v0.13 to v0.14](docs/Migrating-v0.13-to-v0.14.md) covers WebSocket request-ID accessors that changed from `Uuid` to `Option<Uuid>`.

## [0.14.0](https://github.com/deepgram/deepgram-rust-sdk/compare/0.13.0...0.14.0) (2026-10-16)


### ⚠ BREAKING CHANGES

* **websocket:** `WebsocketHandle::request_id()`, `TranscriptionStream::request_id()`, `FluxHandle::request_id()`, `FluxStream::request_id()`, and `FluxSpeakHandle::request_id()` now return `Option<Uuid>` instead of `Uuid`. `None` means the WebSocket upgrade response did not include `dg-request-id`; handle it or format the value with `{:?}`.

### Fixed

* **websocket:** accept upgrades without a dg-request-id header ([6de3367](https://github.com/deepgram/deepgram-rust-sdk/commit/6de33674c19f5bb391d1518f6cf7fa93b911dd23))

## [0.13.0](https://github.com/deepgram/deepgram-rust-sdk/compare/0.12.0...0.13.0) (2026-10-12)


### ⚠ BREAKING CHANGES

* **manage:** `Details::duration` and `Details::total_audio` are now `Option<f64>`; `Details::channels` and `Details::streams` are now `Option<usize>`. Update direct field reads to handle `None` deliberately; an absent legacy meter group does not necessarily represent zero usage.
* **manage:** Management and `Auth::grant` calls now use the configured base URL. Code that relied on a custom-base-URL client sending those calls to the hosted API must create a separate default-hosted client with `Deepgram::new(api_key)` or `Deepgram::with_temp_token(token)`. A base URL with a path prefix must end in `/` to preserve that prefix; without the trailing slash, RFC 3986 resolution replaces the final path segment.
* Streaming metadata and terminal responses are now non-exhaustive and expose extra metadata; external struct literals must be replaced with deserialized values and exhaustive patterns must include `..`. Named Whisper and redaction values now parse to their dedicated variants, so code matching `CustomId` or `Other` for those strings must match the named variants or compare their wire values instead. `Speak::speak_to_file` no longer writes a success message to stdout; print that message in the application if needed.
* **listen:** expose extra metadata on pre-recorded and streaming responses
* **listen:** `StreamResponse::TerminalResponse` is non-exhaustive, so pattern matches must include `..`; its contained `Metadata` cannot be constructed externally with a struct literal.

### Added

* add Phase 1 quick wins for TTS metadata, Whisper models, redaction, response fields, and captions ([65d6c7d](https://github.com/deepgram/deepgram-rust-sdk/commit/65d6c7d25e1e4b0d5063bac7c118436c522d6115))
* **agent:** add Flux and Aura settings with integer Deepgram Speak V2 expressivity ([1e30b0d](https://github.com/deepgram/deepgram-rust-sdk/commit/1e30b0de640fe3c68114bc70dc256ad1a16c3911))
* **agent:** add listen controls, raw messages, typed server events, and forward-compatible unknown values ([1e30b0d](https://github.com/deepgram/deepgram-rust-sdk/commit/1e30b0de640fe3c68114bc70dc256ad1a16c3911))
* **agent:** preserve typed JSON events and synthesized audio in wire order ([1e30b0d](https://github.com/deepgram/deepgram-rust-sdk/commit/1e30b0de640fe3c68114bc70dc256ad1a16c3911))
* **captions:** add SRT and WebVTT helpers with speaker-safe grouping and millisecond timestamps ([65d6c7d](https://github.com/deepgram/deepgram-rust-sdk/commit/65d6c7d25e1e4b0d5063bac7c118436c522d6115))
* **listen:** expose Entity::raw_value to preserve pre-formatting spoken text ([65d6c7d](https://github.com/deepgram/deepgram-rust-sdk/commit/65d6c7d25e1e4b0d5063bac7c118436c522d6115))
* **listen:** expose extra metadata on pre-recorded and streaming responses ([65d6c7d](https://github.com/deepgram/deepgram-rust-sdk/commit/65d6c7d25e1e4b0d5063bac7c118436c522d6115))
* **models:** add configured-base-URL model listing, including outdated models and expanded metadata ([a7187a2](https://github.com/deepgram/deepgram-rust-sdk/commit/a7187a235624bb62e421bf170cd42993b2cf1b29))
* **read:** add TextIntelligence analysis with optional partial-response fields, callbacks, and the standalone read feature ([a7187a2](https://github.com/deepgram/deepgram-rust-sdk/commit/a7187a235624bb62e421bf170cd42993b2cf1b29))
* **self-hosted:** add typed distribution credential management with redacted secrets and forward-compatible scopes ([49a25b9](https://github.com/deepgram/deepgram-rust-sdk/commit/49a25b95802e2a0145d5ac4229adfb75ec85db84))
* **speak:** add streaming TTS options, local validation, bounded close handling, and shared TLS configuration ([49a25b9](https://github.com/deepgram/deepgram-rust-sdk/commit/49a25b95802e2a0145d5ac4229adfb75ec85db84))


### Fixed

* **agent:** prevent inbound audio starvation, bound close handling, require secure remote WebSockets, and redact credentials ([1e30b0d](https://github.com/deepgram/deepgram-rust-sdk/commit/1e30b0de640fe3c68114bc70dc256ad1a16c3911))
* **listen:** fix single-feature cargo docs, terminal transport errors, and response-buffer write stalls ([a7187a2](https://github.com/deepgram/deepgram-rust-sdk/commit/a7187a235624bb62e421bf170cd42993b2cf1b29))
* **listen:** keep the streaming worker running when the idle timer fires without keep-alive ([#186](https://github.com/deepgram/deepgram-rust-sdk/issues/186)) ([1494612](https://github.com/deepgram/deepgram-rust-sdk/commit/1494612c52f5a467d5f27eedb8b4a2b45ee5e147))
* **manage:** decode usage requests that omit the audio meter group ([4622a4a](https://github.com/deepgram/deepgram-rust-sdk/commit/4622a4a1a1d313b12dbd6619855a83efad752eac))
* **manage:** distinguish omitted usage meter groups from zero usage ([4622a4a](https://github.com/deepgram/deepgram-rust-sdk/commit/4622a4a1a1d313b12dbd6619855a83efad752eac))
* **manage:** Scopes::get_scope no longer builds its URL with a trailing space ([8bea4ed](https://github.com/deepgram/deepgram-rust-sdk/commit/8bea4edb17fc3d70172a18d0898cd09b87f4c845))
* **manage:** send management and auth requests to the configured base URL ([8bea4ed](https://github.com/deepgram/deepgram-rust-sdk/commit/8bea4edb17fc3d70172a18d0898cd09b87f4c845))
* **speak:** add named Aura-2 models and prevent Flux TTS terminal-error deadlocks under event backpressure ([49a25b9](https://github.com/deepgram/deepgram-rust-sdk/commit/49a25b95802e2a0145d5ac4229adfb75ec85db84))

## [0.12.0](https://github.com/deepgram/deepgram-rust-sdk/compare/0.11.0...0.12.0)

### Added

- `/v1/listen` streaming responses now preserve unrecognized JSON frames as `StreamResponse::Unknown`, including server `Error` frames and all of their provider fields.

### Changed

- **BREAKING**: a `/v1/listen` provider `Error` frame now arrives as `Ok(StreamResponse::Unknown)` where 0.11.0 surfaced it as `Err`. Code that watched `receive()` for `Err` to notice provider errors stops seeing them; match `StreamResponse::Unknown` and read its `type`, `variant`, `description`, and `message` fields instead.
- **BREAKING**: `send_data`, `finalize`, `keep_alive`, and `close_stream` on a `/v1/listen` streaming handle now return `Err` once the session has ended, where 0.11.0 returned `Ok(())` indefinitely. Code that called one of them on a handle whose session had already failed, and propagated the result with `?`, now surfaces an error where it previously carried on. Handle the error, or stop sending once `receive()` has yielded an `Err` or `None`. Cause: the worker used to drain its command channel after the loop ended, accepting audio that had nowhere to go; the first failed write now ends the session, so every later send reports the failure instead of appearing to succeed. The same write failure is also reported exactly once now — a failed write used to leave the worker running, so each later send to the same dead socket produced another `Err` on the stream and the shutdown path could add one more.

### Fixed

- Streaming speech-to-text (`/v1/listen`): `Results` frames that omit `speech_final`, which the API sends when endpointing is disabled and `interim_results` is off, now parse as `TranscriptResponse` with `speech_final` set to `false`. On 0.11.0 each of those frames surfaced as `Err`, so those streams delivered no transcripts at all.
- WebSocket handshakes (live transcription, Flux speech-to-text, Flux text-to-speech) now send the URL's full authority in the `Host` header, so a base URL on a non-default port (`https://dg.internal.example:8443`, `http://127.0.0.1:54321`) produces `Host: dg.internal.example:8443` rather than `Host: dg.internal.example`. Strict reverse proxies and virtual-host routing on self-hosted deployments could reject or misroute the old value. Default ports are still omitted, so requests to `api.deepgram.com` are unchanged.
- `cargo doc` with a single Cargo feature (for example `--no-default-features --features manage`) no longer reports unresolved intra-doc links from the crate-level feature list and the `with_base_url*` docs to modules that are compiled only under other features. Documentation builds with all features are unchanged.
- Streaming speech-to-text (`/v1/listen` and `/v2/listen`): a transport failure now reaches your code even when your code is behind on responses. Previously, when the bounded response channel (256 items) was full at the moment the worker's write to the socket failed — a `send_data`, `finalize`, `keep_alive`, or `close_stream` (on Flux speech-to-text, also `configure` or `force_end_turn`) reaching a dead peer while your code had not been draining `receive()` — the worker waited for room to forward the terminal error and parked there instead of ending the session; the caller then filled the bounded command channel and parked in `send_data` too, so the call never returned and the error never arrived. What you observe now: the failing send returns `Err`, `receive()` yields the already-buffered responses followed by exactly one `Err` carrying the transport failure, then `None`, and later sends keep failing instead of appearing to succeed. Present on `/v2/listen` since Flux speech-to-text shipped in 0.8.0 and on `/v1/listen` since the low-level streaming handle shipped in 0.6.0. The Flux text-to-speech WebSocket (`/v2/speak`) has the same defect; its fix ships separately.
- Streaming speech-to-text (`/v1/listen`): audio, `finalize`, `keep_alive`, and `close_stream` now keep reaching the wire while your code is behind on responses, on a connection that is perfectly healthy. The worker forwarded each inbound response with a blocking send, so a full response channel parked it there: it stopped writing whatever you handed it, a caller that kept calling `send_data` filled the bounded command channel and parked as well, and the session hung with no transport failure involved at all. Inbound reads now pause while the channel is full, so the backpressure reaches the socket instead of the worker — the behavior `/v2/listen` has had since 0.10.1 — and a write that does fail can end the session and report it.

## [0.11.0](https://github.com/deepgram/deepgram-rust-sdk/compare/0.10.1...0.11.0)

### Added

- `rustls-tls-native-roots` cargo feature: `wss://` WebSocket connections also trust the operating system's certificate store, on top of the bundled webpki roots (never instead of them). For TLS-inspecting proxies (Zscaler, Netskope, …), internal CAs, and self-hosted deployments. Named after the `tokio-tungstenite` and `reqwest` features it mirrors; `rustls-native-certs` honors `SSL_CERT_FILE` / `SSL_CERT_DIR` in place of the platform store. If the store cannot be loaded (a missing or non-PEM `SSL_CERT_FILE`, a container with no store), the client continues with the public roots and reports that state explicitly (see `TlsTrust` below).
- `Deepgram::tls_config(impl Into<Arc<rustls::ClientConfig>>)`: supply your own rustls configuration once, on the client, and every `wss://` WebSocket it opens (live transcription, Flux speech-to-text, Flux text-to-speech) uses it verbatim. `rustls` is re-exported as `deepgram::rustls` so the versions match.
- `DeepgramError::UntrustedTlsCertificate { host, trust, source }`: returned instead of a bare `WsError` when the server certificate's issuer is not in the trust roots. The message ends with the remedy that applies to the trust roots actually in effect: enable the feature, install the CA in the OS store, fix an `SSL_CERT_FILE` whose roots could not be loaded, or adjust the supplied config. Where a hint mentions `SSL_CERT_FILE`, it asks for a PEM bundle holding the CA together with the public roots you rely on, not the CA alone: once set, the variable replaces the OS store for these WebSockets and, on Linux, for the REST client (`reqwest`'s platform verifier reads the same variables), so a file with only the proxy CA would break REST calls to hosts that CA did not sign.
- `deepgram::tls` module with `TlsTrust` (`webpki`, `webpki_and_native`, `webpki_native_unavailable`, `custom`), the trust roots in effect for a connection. `webpki_native_unavailable` means the `rustls-tls-native-roots` feature is on but no native root could be loaded, so only the bundled roots were checked; the load errors are logged at `tracing` WARN level.
- Connect-diagnostics records gain `tls_trust` (present on every `wss://` attempt; absent for plaintext `ws://`, where no TLS handshake occurs) and `tls_resumed` (present once the TLS phase completed). Resumed handshakes are cheaper than full ones, so `tls_handshake_ms` should be compared within one value of `tls_resumed`. Additive; `schema_version` stays 1.

### Changed

- **BREAKING**: A Flux speech-to-text or Flux text-to-speech `wss://` connection behind a TLS-inspecting proxy or private CA that worked on 0.10.1 only because another crate in your dependency graph enabled `tokio-tungstenite/rustls-tls-native-roots` or `native-tls` now fails with `UntrustedTlsCertificate` until you enable `rustls-tls-native-roots` on `deepgram` (or pass `Deepgram::tls_config`). No public signature changed. Cause: every `wss://` WebSocket surface (live transcription, Flux speech-to-text, Flux text-to-speech) now connects through one explicit rustls connector owned by the `Deepgram` client, so trust roots and TLS provider are identical across surfaces and no longer depend on which TLS features other crates enable on `tokio-tungstenite`. Previously only `/v1/listen` with `connect-diagnostics` used an explicit connector, and the Flux surfaces took whatever feature unification produced. None of this applies to plaintext `ws://` connections (an `http://` base URL): they perform no TLS handshake and verify no certificate, so neither the feature nor `tls_config` affects them; keep `http://` to local testing and use `https://` whenever credentials or private traffic are involved.
- The default TLS configuration is built once per `Deepgram` client (on its first WebSocket connect) and reused, so TLS sessions can be resumed across connections from the same client. Before, a fresh configuration was built per attempt and no session was ever resumed.
- The TLS dependencies (`rustls`, `tokio-rustls`, `rustls-pki-types`, `webpki-roots`) are now enabled by the `listen` and `speak` features rather than only by `connect-diagnostics`. They were already present in the dependency graph through `tokio-tungstenite`; nothing new is downloaded.

### Fixed

- With `connect-diagnostics` enabled, connections behind a TLS-inspecting proxy failed even where the same application's 0.10.0 build succeeded: the explicit connector introduced in 0.10.1 bypassed the OS-root merge that `tokio-tungstenite/rustls-tls-native-roots` (enabled elsewhere in the consumer's dependency graph) had been providing through feature unification. Enable `rustls-tls-native-roots` on `deepgram` to restore that behavior explicitly.
- On a client's first connect the OS certificate store (when enabled) is read before any phase timer starts, so it is never charged to `tls_handshake_ms`. That first connect's `connect_duration_ms` can therefore exceed the sum of the phase timings by the one-time trust-store load, which is attributed to no phase. A plaintext `ws://` client never resolves TLS at all, so it does not read the store (or log about it).
- `{:?}` on a `Deepgram` client (or on a sub-client holding one, such as `Transcription` or `Speak`) printed the API key or temporary token: `reqwest::Client`'s Debug output includes its default headers, and the `Authorization` header value was not marked sensitive. It now is, so the header prints as `Sensitive`.

## [0.10.1](https://github.com/deepgram/deepgram-rust-sdk/compare/0.10.0...0.10.1)

### Added

- Flux text-to-speech (`/v2/speak`) support in the new `speak::flux` module:
  - Batch (REST): `Speak::flux_speak_to_file` and `Speak::flux_speak_to_stream` synthesize a complete block of text with `POST /v2/speak`. Query options cover `model` (required, e.g. `Model::FluxHaleyEn`), `encoding`, `sample_rate`, `speed`, `expressivity`, `mip_opt_out`, `tag`, and the REST-only `container`, `bit_rate`, `callback`, `callback_method`, and `priority`.
  - Streaming (WebSocket): `Speak::flux_request(options).handle()` connects to the `/v2/speak` websocket and returns a `FluxSpeakHandle` with `speak`, `flush`, `interrupt`, `configure_speed`, `close`, and `receive`. Server events surface as `FluxSpeakResponse`: binary `Audio` frames plus `Connected`, `SpeechStarted`, `Flushed`, `SpeechMetadata`, `SpeechInterrupted`, `SessionMetadata`, `ConfigureSuccess`/`ConfigureFailure`, `Warning`, `FatalError`, and a forward-compatible `Unknown`.
  - The websocket rejects REST-only options and the REST-only compressed encodings (`mp3`, `opus`, `flac`, `aac`) up front with the new `DeepgramError::InvalidOptions` variant; custom encodings are left for the server to validate.
  - New examples: `flux_tts_batch` and `flux_tts_websocket` under `examples/speak/flux/`.
- `FluxHandle::force_end_turn()` sends the `ForceEndTurn` control message to end the current turn immediately on an external signal (push-to-talk release, DTMF tone, UI event, or an external endpointing stack). Sent while no turn is active, it is silently ignored.
- `FluxResponse::TurnInfo` now exposes `trigger` (`Option<TurnTrigger>`), the cause of a turn ending, reported on `EndOfTurn` events: `Model` (native end-of-turn detection), `Manual` (a `ForceEndTurn` was sent), or `Timeout` (`eot_timeout_ms` elapsed). `TurnTrigger` is an open enum — unrecognized values deserialize as `TurnTrigger::Unknown(String)`, preserving the original wire value so it survives re-serialization.
- `FluxWord` now exposes optional per-word `start` and `end` timings, in seconds.
- New example: `flux_force_end_turn` under `examples/transcription/flux/`.
- Opt-in connect diagnostics behind the new `connect-diagnostics` cargo feature, for live transcription (`/v1/listen`) WebSocket connections (other WebSocket surfaces are not covered yet). Configuring a sink via `WebsocketBuilder::diagnostics` makes the SDK establish the streaming connection in four individually timed phases (DNS, TCP connect, TLS handshake, WebSocket upgrade) and emit one `diagnostics::ConnectRecord` per connect attempt. New example: `connect_diagnostics`.
  - Records are emitted for every attempt — including attempts cancelled by a caller-side `tokio::time::timeout`, and failed upgrades, which capture the `dg-request-id` and `dg-error` response headers.
  - Records serialize to flat JSON for JSONL pipelines (`schema_version: 1`, additive-only). The recorded URL is reduced to scheme, host, port, and path — userinfo and query parameters are never persisted.
  - TLS note: with the feature enabled, both the timed and the untimed `/v1/listen` connect paths are handed one explicit rustls connector (webpki trust roots, crate-default provider), so downstream feature unification — e.g. a consumer also enabling `tokio-tungstenite/native-tls` — cannot make the two paths select different TLS providers. Without the feature, the stock connect path runs unchanged.

### Changed

- The `speak` feature now enables the websocket dependencies (`tungstenite`, `tokio-tungstenite`), and `DeepgramError::WsError` is available under `speak` as well as `listen`. No API change for default-feature users.

### Fixed

- The Flux connection workers (STT and TTS) now end on the first terminal transport error (forwarding it exactly once) and complete the WebSocket closing handshake promptly when the server initiates the close, instead of leaving the close acknowledgement queued until socket teardown. After the session ends — peer close or terminal error — sends from the handle (`FluxHandle::send_data`/`configure`/`force_end_turn`, `FluxSpeakHandle::speak`/`flush`/`interrupt`/`configure_speed`) return an error instead of silently discarding the message.

## [0.10.0](https://github.com/deepgram/deepgram-rust-sdk/compare/0.9.2...0.10.0)

### Added

- Multilingual Flux support: `Model::FluxGeneralMulti` selects the `flux-general-multi` model, and `OptionsBuilder::language_hint` takes BCP-47 codes that serialize as repeated `language_hint=…` query params.
- `FluxResponse::TurnInfo` now exposes `languages` (detected on the turn) and `languages_hinted` (active hints for the request).
- Mid-session reconfiguration: `FluxHandle::configure(ConfigureRequest)` adjusts thresholds, keyterms, and language hints without restarting the WebSocket. Server replies surface as the new `FluxResponse::ConfigureSuccess` / `ConfigureFailure` variants. `ConfigureRequest` and `ConfigureThresholds` are `#[non_exhaustive]` and built via `new()` + `with_*` methods.
- New examples: `flux_multi_language` and `flux_dynamic_configure` under `examples/transcription/flux/`, plus `examples/audio/bueller-mono.wav` (a mono Linear16 downmix of the existing stereo sample) so the Flux examples have enough audio + trailing silence to trigger `EndOfTurn` against the live server.

### Changed

- **BREAKING**: `FluxResponse::TurnInfo` is now `#[non_exhaustive]` and gained the `languages` and `languages_hinted` fields. Callers destructuring `TurnInfo` with a literal struct pattern must add `..` (or explicitly name the new fields).

## [0.9.2](https://github.com/deepgram/deepgram-rust-sdk/compare/0.9.1...0.9.2)

### Fixed

- Fix occasional panic in WebSocket keep-alive when `close_stream()` closes the internal channel before the worker's keep-alive timer fires ([#143](https://github.com/deepgram/deepgram-rust-sdk/issues/143)).

### Added

- New example `16_keepalive_close_stream` demonstrating correct keep-alive + close_stream usage.

## [0.9.1](https://github.com/deepgram/deepgram-rust-sdk/compare/0.9.0...0.9.1)

### Fixed

- Fix `Container::None` serialization typo (`"nonne"` → `"none"`) that caused 400 errors from the TTS API when requesting raw audio output.
- Add missing `User-Agent` header to WebSocket handshake requests for streaming and Flux endpoints, fixing compatibility with AWS WAF and similar firewalls.
- Replace broken Discord badge in README with working shields.io badge.
- Flux WebSocket now handles unknown message types gracefully instead of producing stream-breaking deserialization errors. `FluxResponse::Unknown` preserves the raw JSON; `TurnEvent::Unknown` catches unrecognized event strings. Both enums are `#[non_exhaustive]`, so this is non-breaking.

## [0.9.0](https://github.com/deepgram/deepgram-rust-sdk/compare/0.8.0...0.9.0)

### Changed

- **BREAKING**: Upgrade `reqwest` from 0.12 to 0.13. Consumers using re-exported `ReqwestError`, `RequestBuilder`, or `reqwest::Body` types must also upgrade to `reqwest` 0.13.
- Upgrade `http` from 1.3 to 1.4. Consumers using re-exported `HttpError` must also upgrade to `http` 1.4.
- TLS backend changed from `ring` to `aws-lc-rs` via rustls update. Certificate verification now uses platform-native trust stores via `rustls-platform-verifier`.
- Reqwest feature `rustls-tls` renamed to `rustls`; `query` feature now explicitly enabled.

## [0.8.0](https://github.com/deepgram/deepgram-rust-sdk/compare/0.6.2...0.8.0)

- Add Flux conversational speech recognition model support (`flux-general-en`)
  - New `flux_request()` and `flux_request_with_options()` methods for Flux streaming
  - Support for turn-based conversation detection with `FluxResponse` types
  - Configurable end-of-turn detection parameters (`eot_threshold`, `eager_eot_threshold`, `eot_timeout_ms`)
  - New `TurnEvent` enum: `StartOfTurn`, `EndOfTurn`, `EagerEndOfTurn`, `TurnResumed`, `Update`
  - Examples: `simple_flux` (file streaming) and `microphone_flux` (real-time microphone)
  - Uses `/v2/listen` endpoint for Flux API
- Update documentation to point to [deepgram/deepgram-rust-sdk](https://github.com/deepgram/deepgram-rust-sdk).
- Added support for [short-lived auth tokens](https://developers.deepgram.com/reference/auth/tokens/grant) using Deepgram `v1/auth/grant` API

## [0.6.1](https://github.com/deepgram/deepgram-rust-sdk/compare/0.6.1...0.6.2)

## [0.6.1](https://github.com/deepgram/deepgram-rust-sdk/compare/0.6.0...0.6.1)

- Implement `From<String>` for `Model`, `Language`, and `Redact`
- Add callback support to websocket connections.

## [0.6.0](https://github.com/deepgram/deepgram-rust-sdk/compare/0.5.0...0.6.0) - 2024-08-08

### Migrating from 0.4.0 -> 0.6.0

#### Module Imports

```rust
use deepgram::{
---    transcription::prerecorded::{
+++    common::{
        audio_source::AudioSource,
        options::{Language, Options},
    },
    Deepgram, DeepgramError,
};
```

#### Streaming Changes

We have exposed a low-level, message-based interface to the websocket API:

```rust
use futures::select;

let mut handle = dg
    .transcription()
    .stream_request()
    .handle()
    .await?;

loop {
    select! {
        _ = tokio::time::sleep(Duration::from_secs(3)) => handle.keep_alive().await,
        _ = handle.send_data(data_chunk()).fuse() => {}
        response = handle.receive().fuse() => {
            match response {
                Some(response) => println!("{response:?}"),
                None => break,
            }
        }
    }
}
handle.close_stream().await;
```

No need to call `.start()` to begin streaming data.

```rust
let mut results = dg
    .transcription()
    .stream_request_with_options(Some(&options))
    .file(PATH_TO_FILE, AUDIO_CHUNK_SIZE, Duration::from_millis(16))
---    .await
---    .start()
    .await;
```

Now you can pass Options using stream_request_with_options

```rust
let options = Options::builder()
    .smart_format(true)
    .language(Language::en_US)
    .build();

let mut results = dg
    .transcription()
    .stream_request_with_options(Some(&options))
    .file(PATH_TO_FILE, AUDIO_CHUNK_SIZE, Duration::from_millis(16))
    .await?
```

Some Enums have changed and may need to be updated

### Changed

- Add streaming features
- Add support for pre-recorded features when streaming
- Add Speech to Text
- Reorganize Code

### Streaming Features

- endpointing
- utterance_end_ms
- interim_results
- no_delay
- vad_events

### Streaming Functions

- keep_alive

### New Streaming Message Types

- Utterance End
- Speech Started

### Pre-Recorded Features

- encoding
- smart_format
- callback
- callback_method
- filler_words
- paragraphs
- diarize_version
- dictation
- measurements
- extra

### Pre-Recorded Audio Intelligence Features

- detect_entities
- sentiment
- topics
- summarize
- intents
- custom_intents
- custom_intent_mode
- topics
- custom_topics
- custom_topic_mode

## [0.5.0](https://github.com/deepgram/deepgram-rust-sdk/compare/0.4.0...0.5.0) - 2024-07-08

- Deprecate tiers and add explicit support for all currently available models.
- Expand language enum to include all currently-supported languages.
- Add (default on) feature flags for live and prerecorded transcription.
- Support arbitrary query params in transcription options.

## [0.4.0](https://github.com/deepgram/deepgram-rust-sdk/compare/0.3.0...0.4.0) - 2023-11-01

### Added

- `detect_language` option.

### Changed

- Remove generic from `Deepgram` struct.
- Upgrade dependencies: `tungstenite`, `tokio-tungstenite`, `reqwest`.

## [0.3.0](https://github.com/deepgram/deepgram-rust-sdk/compare/0.2.1...0.3.0) - 2023-07-26

### Added

- Derive `Serialize` for all response types.

### Fixed

- Use the users builder options when building a streaming URL.
- Make sure that `Future` returned from `StreamRequestBuilder::start()` is `Send`.

### Changed

- Use Rustls instead of OpenSSL.
