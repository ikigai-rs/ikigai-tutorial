# Issuing and verifying an Open Badge

A credential says what a learner achieved, and carries a proof another party can check.
This chapter runs the five resources in **ikigai-credential 0.2.0**: the issuer, the
achievement, the sealed issue Sink, the resulting credential and the verify Source. The
example uses a workspace kernel with `ikigai-core` 0.5.11 and the published credential crate.
Run it from the repository root:

```console
cargo run --locked -p credential-chapter
cargo test --locked -p credential-chapter
```

The complete program is [in the repository](https://github.com/ikigai-rs/ikigai-tutorial/tree/main/crates/credential-chapter).
It uses an in-memory atom store, a fixed clock, a fixed test key and fixture endpoints for
completion, the release and the secret. These are teaching fixtures, not a production issuer.
A real host must protect its private key, supply trustworthy completion and release data, and
persist its atoms. The fixture is adapted from the published crate's resource tests.

## Mounting the space

`resource::Config` names the issuer's Open Badges Profile, `did:web` identity, public
credential IRI template and key history. It also names templates for the course release and
enrollment completion. The host mounts `resource::space` alongside signing, logging and the
fixtures. The credential space and kernel both use core 0.4; the crate also brings core 0.5
transitively through its RDF dependency. They are distinct Rust types. The templates tell the
space where to ask for its inputs:

```rust,ignore
{{#include ../../../../crates/credential-chapter/src/main.rs:config}}
```

The host assembles the spaces and supplies a clock:

```rust,ignore
{{#include ../../../../crates/credential-chapter/src/main.rs:host}}
```

The example extends ikigai-log's vocabulary with the credential vocabulary. Each successful
issuance writes a log entry attributed to the issuing principal, naming the enrollment and
credential, without the holder's subject data. Its secret endpoint stands in for a protected
secret store; the signing endpoint reads that key through the kernel.

## Issuer and achievement

`urn:credential:issuer:name:iriref` is an open Source for the issuer's Profile. The open
Source `urn:credential:achievement:course:rdf-intro:release:2026-1` composes an Achievement
from the release description. The fixture supplies its name, description, criteria,
alignment and image. These describe the achievement; they do not themselves establish that
an enrollment completed it. The example's completion endpoint supplies that separate decision.

## Issue once

The Sink at `urn:credential:issue:enrollment:e-1` requires `urn:cap:credential:issue`,
`urn:cap:sign` and `urn:cap:log:write`, plus any configured secret scopes. It refuses an
incomplete enrollment and refuses a second issuance for the same enrollment. The caller gives
a display name and exactly one of a holder-controlled `did:key` or an email; the email form
is salted and hashed. Optional evidence is what the holder chooses to make public.

```rust,ignore
{{#include ../../../../crates/credential-chapter/src/main.rs:issue}}
```

On success the Sink returns a `text/uri-list` naming the new atom. Reading that atom requires
`urn:cap:credential:read`; it returns an `application/vc` JSON-LD credential. Its public `id`
is separate from the kernel's atom name. The signature uses Data Integrity's
`eddsa-rdfc-2022` suite over an Open Badges 3.0 credential (also a W3C Verifiable Credential 2.0).

## Verify and change

The open `urn:credential:verify` Source takes the credential as `in` and optionally a `now`
time. It checks the proof, its relationship to the issuer, the configured issuer key history
and the validity window. It does not fetch unknown keys. Status lists are not built, so even a
valid verdict explicitly says status was not checked. A valid proof alone does not establish
that a holder is the person presenting it or that an issuer is trusted for a particular use.

```rust,ignore
{{#include ../../../../crates/credential-chapter/src/main.rs:read_verify}}
```

The program first demonstrates the sealed Sink's refusal, then issues and verifies a badge,
changes its name, and checks that verification rejects the changed document:

```rust,ignore
{{#include ../../../../crates/credential-chapter/src/main.rs:run}}
```

## What an outside verifier sees

The portable artifact is the signed JSON-LD document, not the kernel's atom name or its
capability. The [credential crate's interoperability tests](https://github.com/ikigai-rs/ikigai-credential/tree/v0.2.0/crates/ikigai-credential/tests)
exercise issuance in both directions with SpruceID `ssi` and the Digital Credentials
Consortium's `verifier-core`; the latter also checks the Open Badges 3.0 JSON Schema. Those
are upstream offline tests, not checks run by this example. Verifiers still need their own
issuer key and trust decisions. The public credential page and status lists remain planned.
