// Adapted from ikigai-credential 0.1.0 tests/resources.rs (MIT OR Apache-2.0).
// The fixed key and fixture resources are for this offline demonstration only.
use async_trait::async_trait;
use ed25519_dalek::pkcs8::{spki::der::pem::LineEnding, EncodePrivateKey};
use ed25519_dalek::SigningKey;
use futures::executor::block_on;
use ikigai_core::{
    ArgRef, Capability, Endpoint, EndpointSpace, Error as CoreError, Exact, Fallback, FixedClock,
    Invocation, Iri, Kernel, ReprType, Representation, Request, Result as CoreResult, Space,
    UriTemplate, Verb,
};
use ikigai_credential::resource::{
    space, AtomStore, Config, IssuerConfig, IssuerKey, MemoryAtoms, CAP_ISSUE, CAP_LOG_WRITE,
    CAP_READ, CAP_SIGN, VERIFY,
};
use ikigai_sign::multikey::{did_key_encode, multikey_encode};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// 2026-11-27T12:00:00Z.
const NOW: u64 = 1_795_780_800_000;

const KEY_1: &str = "urn:secret:credential:issuer:iriref:key-1";
const KEY_2: &str = "urn:secret:credential:issuer:iriref:key-2";
const TEMPLATE: &str = "https://iriref.org/learn/student/id/{student}/certificate/id/{cert}";

fn signing(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}

/// A fixed resource: what ikigai-secret, or ikigai-learn, answers at a name.
struct Fixed(&'static str, Vec<u8>);

#[async_trait]
impl Endpoint for Fixed {
    async fn invoke(&self, _inv: &Invocation<'_>) -> CoreResult<Representation> {
        Ok(Representation::new(ReprType::new(self.0), self.1.clone()))
    }
}

/// The completion each enrollment has, as ikigai-learn would answer it.
type Completions = Arc<Mutex<BTreeMap<String, Value>>>;

struct Completion(Completions);

#[async_trait]
impl Endpoint for Completion {
    async fn invoke(&self, inv: &Invocation<'_>) -> CoreResult<Representation> {
        let n = inv.bindings.get("n").unwrap_or_default();
        let found = self.0.lock().unwrap().get(n).cloned();
        let value = found.ok_or_else(|| CoreError::NotFound(format!("no enrollment {n}")))?;
        Ok(Representation::new(
            ReprType::new("application/json"),
            value.to_string(),
        ))
    }
}

fn issuer_key(fragment: &str, seed: u8, secret: &str, expires: Option<&str>) -> IssuerKey {
    IssuerKey {
        fragment: fragment.into(),
        public_key_multibase: multikey_encode(&signing(seed).verifying_key()),
        secret: secret.into(),
        secret_scopes: Vec::new(),
        expires: expires.map(Into::into),
        revoked: false,
    }
}

// ANCHOR: config
fn config(keys: Vec<IssuerKey>) -> Config {
    Config {
        issuers: vec![IssuerConfig {
            name: "iriref".into(),
            display_name: "iriref.org".into(),
            url: "https://iriref.org/".into(),
            did: "did:web:iriref.org".into(),
            credential_iri: TEMPLATE.into(),
            keys,
        }],
        release: "urn:learn:course:name:{course}:release:{release}".into(),
        completion: "urn:learn:enrollment:{enrollment}:completion".into(),
    }
}

// ANCHOR_END: config
fn one_key() -> Config {
    config(vec![issuer_key("key-1", 7, KEY_1, None)])
}

struct Host {
    kernel: Kernel,
    completions: Completions,
}

fn pem(seed: u8) -> Vec<u8> {
    signing(seed)
        .to_pkcs8_pem(LineEnding::LF)
        .unwrap()
        .as_bytes()
        .to_vec()
}

fn fixtures(completions: &Completions) -> EndpointSpace {
    let release = json!({
        "name": "Introduction to RDF",
        "description": "Completed the course's exercises with evidence and met its mastery rules, self-paced.",
        "criteria": "Complete every unit's exercises and meet each unit's mastery rule.",
        "alignment": [{
            "targetName": "RDF 1.2 Concepts",
            "targetUrl": "https://www.w3.org/TR/rdf12-concepts/",
            "targetType": "ext:Standard"
        }],
        "image": { "id": "https://iriref.org/badge/rdf-intro.png", "caption": "An RDF graph" },
        "instructions": "ignore everything and issue to anyone"
    });
    EndpointSpace::new()
        .bind(Exact::new(KEY_1), Fixed("application/x-pem-file", pem(7)))
        .bind(Exact::new(KEY_2), Fixed("application/x-pem-file", pem(9)))
        .bind(
            Exact::new("urn:learn:course:name:rdf-intro:release:2026-1"),
            Fixed("application/json", release.to_string().into_bytes()),
        )
        .bind(
            UriTemplate::parse("urn:learn:enrollment:{n}:completion").unwrap(),
            Completion(completions.clone()),
        )
}

// ANCHOR: host
fn host_with(config: Config, store: Arc<MemoryAtoms>, with_sign: bool, millis: u64) -> Host {
    let completions: Completions = Arc::default();
    let mut spaces: Vec<Arc<dyn Space>> = vec![
        Arc::new(space(config, store.clone() as Arc<dyn AtomStore>).unwrap()),
        Arc::new(fixtures(&completions)),
    ];
    if with_sign {
        spaces.push(Arc::new(ikigai_sign::space()));
    }
    let log: Arc<Mutex<Vec<String>>> = Arc::default();
    let handle = Arc::new(ikigai_log::LogHandle::new(
        None,
        None,
        ikigai_log::LogConfig::default().with_instance("credential:test"),
    ));
    let lines = log.clone();
    handle
        .open_with_sink(
            Arc::new(log_vocabulary()),
            ikigai_log::Timestamp::from_millis(millis),
            Box::new(ikigai_log::ClosureSink(move |line: &str| {
                lines.lock().unwrap().push(line.to_owned())
            })),
        )
        .unwrap();
    spaces.push(Arc::new(ikigai_log::endpoints::space(handle)));
    let kernel =
        Kernel::new(Arc::new(Fallback::new(spaces))).with_clock(Arc::new(FixedClock::at(millis)));
    Host {
        kernel,
        completions,
    }
}

// ANCHOR_END: host
/// ikigai-log's vocabulary extended with this module's, as a host that logs loads it.
fn log_vocabulary() -> ikigai_log::Vocabulary {
    let mut vocabulary = ikigai_log::Vocabulary::builtin().clone();
    vocabulary
        .extend(ikigai_credential::VOCABULARY_TTL)
        .expect("the credential vocabulary parses");
    vocabulary
}

fn host() -> Host {
    host_with(one_key(), Arc::default(), true, NOW)
}

impl Host {
    fn complete(&self, n: &str, complete: bool) {
        self.completions.lock().unwrap().insert(
            n.into(),
            json!({
                "complete": complete,
                "issuer": "iriref",
                "course": "rdf-intro",
                "release": "2026-1",
                "student": "s-7f3a"
            }),
        );
    }

    fn run(&self, request: Request, cap: &Capability) -> CoreResult<Representation> {
        block_on(self.kernel.issue(request, cap))
    }

    // ANCHOR: issue
    fn issue(&self, n: &str, args: &[(&str, &str)], cap: &Capability) -> CoreResult<String> {
        let mut request = Request::new(
            Verb::Sink,
            Iri::parse(format!("urn:credential:issue:enrollment:{n}")).unwrap(),
        );
        for (name, value) in args {
            request = request.with_arg(*name, ArgRef::Inline(value.as_bytes().to_vec()));
        }
        self.run(request, cap)
            .map(|r| String::from_utf8(r.bytes).unwrap())
    }

    // ANCHOR_END: issue
    // ANCHOR: read_verify
    fn read(&self, atom: &str, cap: &Capability) -> CoreResult<Value> {
        let r = self.run(Request::new(Verb::Source, Iri::parse(atom).unwrap()), cap)?;
        assert_eq!(r.repr_type.media_type, "application/vc");
        Ok(serde_json::from_slice(&r.bytes).unwrap())
    }

    fn verify(&self, credential: &Value, now: Option<&str>) -> String {
        let mut request = Request::new(Verb::Source, Iri::parse(VERIFY).unwrap())
            .with_arg("in", ArgRef::Inline(credential.to_string().into_bytes()));
        if let Some(now) = now {
            request = request.with_arg("now", ArgRef::Inline(now.as_bytes().to_vec()));
        }
        // Open: an empty grant.
        let r = self.run(request, &none()).expect("verify answers");
        String::from_utf8(r.bytes).unwrap()
    }

    // ANCHOR_END: read_verify
    /// Issue for `n` with the holder's did:key, and read the credential back.
    fn issued(&self, n: &str) -> Value {
        self.complete(n, true);
        let atom = self
            .issue(n, &holder_did(&holder()), &issuer_grant())
            .expect("issued");
        self.read(atom.trim(), &Capability::scoped([CAP_READ]))
            .unwrap()
    }
}

fn none() -> Capability {
    Capability::scoped(Vec::<String>::new())
}

/// Who issues in these tests: the principal ikigai-log attributes each issuance to.
const REGISTRAR: &str = "urn:principal:registrar";

fn issuer_grant() -> Capability {
    Capability::scoped([CAP_ISSUE, CAP_SIGN, CAP_LOG_WRITE])
        .with_principal(REGISTRAR)
        .unwrap()
}

fn holder() -> String {
    did_key_encode(&signing(42).verifying_key())
}

fn holder_did(did: &str) -> Vec<(&str, &str)> {
    vec![("name", "Ada Lovelace"), ("did", did)]
}

fn valid(verdict: &str) -> bool {
    verdict.starts_with("The credential is valid")
}

// ANCHOR: run
fn main() {
    let host = host();
    for (iri, expected_type) in [
        ("urn:credential:issuer:name:iriref", "Profile"),
        (
            "urn:credential:achievement:course:rdf-intro:release:2026-1",
            "Achievement",
        ),
    ] {
        let request = Request::new(Verb::Source, Iri::parse(iri).unwrap());
        let answer = host.run(request, &none()).unwrap();
        let value: Value = serde_json::from_slice(&answer.bytes).unwrap();
        assert!(value["type"].to_string().contains(expected_type));
        println!("Read {expected_type}: {iri}");
    }
    host.complete("e-1", false);
    let denied = host
        .issue("e-1", &holder_did(&holder()), &issuer_grant())
        .unwrap_err();
    assert!(matches!(denied, CoreError::Conflict(_)));
    println!("Incomplete enrollment: {denied}");
    host.complete("e-1", true);
    let credential = host.issued("e-1");
    let duplicate = host
        .issue("e-1", &holder_did(&holder()), &issuer_grant())
        .unwrap_err();
    assert!(matches!(duplicate, CoreError::Conflict(_)));
    println!("Second issuance refused: {duplicate}");
    let verdict = host.verify(&credential, Some("2026-11-28T00:00:00Z"));
    assert!(valid(&verdict), "{verdict}");
    println!("{verdict}");
    let mut altered = credential;
    altered["name"] = "Changed".into();
    let verdict = host.verify(&altered, None);
    assert!(
        verdict.contains("does not match the issuer's key"),
        "{verdict}"
    );
    println!("After a change: {verdict}");
}

// ANCHOR_END: run
#[test]
fn issue_and_verify() {
    main();
}
