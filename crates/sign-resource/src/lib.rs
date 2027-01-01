//! "Signing a resource": ikigai-sign 0.7.2 in a host of its own.
//!
//! The host mounts the signing module beside three fixed resources: a tic-tac-toe board and
//! the two halves of a signing key. The program in `src/bin/sign.rs` reads the board, signs
//! it, checks the signature, and reads the JSON verdict; then it changes one byte and reads
//! the reason the verdict gives.
//!
//! Every key here is a published test key, never a live one: RFC 8037 appendix A.1 (the
//! RFC 8032 section 7.1 test 1 key) signs the board, and the RFC 8032 test 2 key is the one
//! the host names for bare signatures.

use std::sync::Arc;

use futures::executor::block_on;
use ikigai_core::{
    ArgRef, Capability, EndpointSpace, Exact, Fallback, FnEndpoint, Iri, Kernel, ReprType,
    Representation, Request, Result as CoreResult, Space, Verb,
};

/// The resource the chapter signs: a tic-tac-toe board, one row per line.
pub const BOARD: &str = "urn:iki:tutorial:sign:board";
/// The private half of the board's signing key (PKCS8 PEM).
pub const PRIVATE_KEY: &str = "urn:iki:tutorial:sign:key:private";
/// The public half (SPKI PEM): what a checker is given.
pub const PUBLIC_KEY: &str = "urn:iki:tutorial:sign:key:public";
/// The one key the host names for bare signatures on `urn:sign:raw`.
pub const RAW_KEY: &str = "urn:iki:tutorial:sign:key:raw";

const BOARD_TEXT: &str = "X O X\n. X O\n. . X\n";

/// RFC 8037 appendix A.1's Ed25519 key, PKCS8.
const PRIVATE_PEM: &str = "-----BEGIN PRIVATE KEY-----\n\
    MC4CAQAwBQYDK2VwBCIEIJ1hsZ3v/VpguoRK9JLsLMREScVpezJpGXA7rAMcrn9g\n\
    -----END PRIVATE KEY-----\n";
/// The same key's public half, SPKI.
const PUBLIC_PEM: &str = "-----BEGIN PUBLIC KEY-----\n\
    MCowBQYDK2VwAyEA11qYAYKxCrfVS/7TyWQHOg7hcvPapiMlrwIaaPcHURo=\n\
    -----END PUBLIC KEY-----\n";
/// RFC 8032 section 7.1 test 2's Ed25519 key, PKCS8: kept for bare signatures only.
const RAW_PEM: &str = "-----BEGIN PRIVATE KEY-----\n\
    MC4CAQAwBQYDK2VwBCIEIEzNCJso/5banbbDRuwRTg9bijGfNaumJNqM9u1PuKb7\n\
    -----END PRIVATE KEY-----\n";

fn fixed(media: &'static str, body: &'static str) -> FnEndpoint {
    FnEndpoint::new("fixed", move |_| {
        Ok(Representation::new(ReprType::new(media), body))
    })
}

// ANCHOR: space
/// The chapter's host: the signing module, and the resources it signs with and over.
pub fn space() -> Arc<dyn Space> {
    let resources = EndpointSpace::new()
        .bind(Exact::new(BOARD), fixed("text/plain", BOARD_TEXT))
        .bind(
            Exact::new(PRIVATE_KEY),
            fixed("application/x-pem-file", PRIVATE_PEM),
        )
        .bind(
            Exact::new(PUBLIC_KEY),
            fixed("application/x-pem-file", PUBLIC_PEM),
        )
        .bind(
            Exact::new(RAW_KEY),
            fixed("application/x-pem-file", RAW_PEM),
        );
    // `space()` would name no key for bare signatures; this host names one.
    let sign = ikigai_sign::space_with_raw_keys([RAW_KEY]);
    Arc::new(Fallback::new(vec![
        Arc::new(sign) as Arc<dyn Space>,
        Arc::new(resources),
    ]))
}
// ANCHOR_END: space

/// The chapter's kernel over [`space`].
pub fn kernel() -> Kernel {
    Kernel::new(space())
}

fn request(iri: &str, args: &[(&str, &[u8])]) -> Request {
    args.iter().fold(
        Request::new(Verb::Source, Iri::parse(iri).expect("a valid IRI")),
        |request, (name, value)| request.with_arg(*name, ArgRef::Inline(value.to_vec())),
    )
}

/// Issue a Source request under `cap`.
pub fn source(
    kernel: &Kernel,
    iri: &str,
    args: &[(&str, &[u8])],
    cap: &Capability,
) -> CoreResult<Representation> {
    block_on(kernel.issue(request(iri, args), cap))
}

/// A grant with no capabilities: what an anonymous checker holds.
pub fn nobody() -> Capability {
    Capability::scoped(Vec::<String>::new())
}

// ANCHOR: sign
/// Sign `bytes` with the board's key. Needs `urn:cap:sign`; answers a signature graph.
pub fn sign(kernel: &Kernel, bytes: &[u8]) -> CoreResult<String> {
    let signer = Capability::scoped([ikigai_sign::CAP_SIGN]);
    let args: &[(&str, &[u8])] = &[("in", bytes), ("key", PRIVATE_KEY.as_bytes())];
    let graph = source(kernel, "urn:sign:sign", args, &signer)?;
    Ok(String::from_utf8(graph.bytes).expect("Turtle is UTF-8"))
}
// ANCHOR_END: sign

// ANCHOR: verify
/// Check `bytes` against a signature graph and the public key; the verdict is one JSON
/// object. Open: no grant.
pub fn verify(kernel: &Kernel, bytes: &[u8], graph: &str) -> String {
    let args: &[(&str, &[u8])] = &[
        ("in", bytes),
        ("sig", graph.as_bytes()),
        ("key", PUBLIC_KEY.as_bytes()),
        ("format", b"json"),
    ];
    let verdict = source(kernel, "urn:sign:verify", args, &nobody()).expect("a verdict");
    assert_eq!(
        verdict.repr_type.media_type,
        ikigai_sign::MEDIA_VERDICT_JSON
    );
    String::from_utf8(verdict.bytes).expect("JSON is UTF-8")
}

/// The verdict's `reason`: a word a program compares, unlike the `text` meant for people.
pub fn reason(verdict: &str) -> String {
    let verdict: serde_json::Value = serde_json::from_str(verdict).expect("one JSON object");
    verdict["reason"].as_str().expect("a reason").to_owned()
}
// ANCHOR_END: verify

#[cfg(test)]
mod tests {
    use super::*;
    use ikigai_core::Error;
    use serde_json::Value;

    fn json(verdict: String) -> Value {
        serde_json::from_str(&verdict).unwrap()
    }

    fn board(kernel: &Kernel) -> Vec<u8> {
        source(kernel, BOARD, &[], &nobody()).unwrap().bytes
    }

    #[test]
    fn a_signature_checks_and_one_changed_byte_does_not() {
        let kernel = kernel();
        let bytes = board(&kernel);
        let graph = sign(&kernel, &bytes).unwrap();
        // No timestamp, and Ed25519 is deterministic: another kernel signs the same graph.
        assert_eq!(sign(&super::kernel(), &bytes).unwrap(), graph);
        let valid = json(verify(&kernel, &bytes, &graph));
        assert_eq!(valid["outcome"], "valid");
        assert_eq!(valid["reason"], "verified");
        assert_eq!(valid["algorithm"], "Ed25519");
        let mut changed = bytes.clone();
        changed[0] = b'O';
        let invalid = json(verify(&kernel, &changed, &graph));
        assert_eq!(invalid["outcome"], "invalid");
        assert_eq!(invalid["reason"], "content-hash-mismatch");
        assert!(invalid["signer"].is_null());
    }

    /// The text answer is the JSON's `text` and a newline: `format=json` adds a face.
    #[test]
    fn the_text_answer_is_the_json_text() {
        let kernel = kernel();
        let bytes = board(&kernel);
        let graph = sign(&kernel, &bytes).unwrap();
        let args: &[(&str, &[u8])] = &[
            ("in", &bytes),
            ("sig", graph.as_bytes()),
            ("key", PUBLIC_KEY.as_bytes()),
        ];
        let text = source(&kernel, "urn:sign:verify", args, &nobody()).unwrap();
        let json = json(verify(&kernel, &bytes, &graph));
        let text = String::from_utf8(text.bytes).unwrap();
        assert_eq!(Some(text.trim_end_matches('\n')), json["text"].as_str());
    }

    #[test]
    fn signing_needs_urn_cap_sign() {
        let kernel = kernel();
        let args: &[(&str, &[u8])] = &[("in", b"X"), ("key", PRIVATE_KEY.as_bytes())];
        let refused = source(&kernel, "urn:sign:sign", args, &nobody()).unwrap_err();
        assert!(matches!(refused, Error::Denied(_)), "{refused:?}");
    }

    /// `mode=complete` does the signature math every time, and gives the default's answer.
    #[test]
    fn complete_mode_gives_the_same_verdict() {
        let kernel = kernel();
        let bytes = board(&kernel);
        let graph = sign(&kernel, &bytes).unwrap();
        let mut changed = bytes.clone();
        changed[0] = b'O';
        for message in [&bytes, &changed] {
            let base: Vec<(&str, &[u8])> = vec![
                ("in", message),
                ("sig", graph.as_bytes()),
                ("key", PUBLIC_KEY.as_bytes()),
            ];
            let mut complete = base.clone();
            complete.push(("mode", b"complete"));
            let default = source(&kernel, "urn:sign:verify", &base, &nobody()).unwrap();
            let complete = source(&kernel, "urn:sign:verify", &complete, &nobody()).unwrap();
            assert_eq!(default.bytes, complete.bytes);
        }
    }

    /// `urn:sign:jwk` (open) gives the public key as a JWK: RFC 8037 appendix A.2's.
    #[test]
    fn the_public_key_as_a_jwk() {
        let kernel = kernel();
        let args: &[(&str, &[u8])] = &[("key", PUBLIC_KEY.as_bytes())];
        let jwk = source(&kernel, "urn:sign:jwk", args, &nobody()).unwrap();
        let jwk: Value = serde_json::from_slice(&jwk.bytes).unwrap();
        assert_eq!(jwk["kty"], "OKP");
        assert_eq!(jwk["crv"], "Ed25519");
        assert_eq!(jwk["x"], "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo");
        assert!(jwk.get("d").is_none());
    }

    // ANCHOR: raw
    /// A bare signature needs `urn:cap:sign:raw` and a key the host named. `urn:cap:sign`
    /// alone signs graphs, never bare bytes.
    #[test]
    fn a_bare_signature_has_its_own_capability() {
        let kernel = kernel();
        let raw = |key: &str, cap: &Capability| {
            let args: &[(&str, &[u8])] = &[("in", b"X O X"), ("key", key.as_bytes())];
            source(&kernel, "urn:sign:raw", args, cap)
        };
        let graphs = Capability::scoped([ikigai_sign::CAP_SIGN]);
        let bare = Capability::scoped([ikigai_sign::CAP_SIGN_RAW]);
        assert!(matches!(raw(RAW_KEY, &graphs), Err(Error::Denied(_))));
        assert!(matches!(raw(PRIVATE_KEY, &bare), Err(Error::Denied(_))));
        let signature = raw(RAW_KEY, &bare).unwrap();
        assert_eq!(signature.bytes.len(), ikigai_sign::RAW_SIGNATURE_LEN);
    }
    // ANCHOR_END: raw
}
