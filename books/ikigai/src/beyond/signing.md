# Signing a resource

A signature lets anyone check that a resource is the one its signer signed. The check needs
only the bytes, the signature and the signer's public key, so it works on any host, whatever
path the bytes came by. In ikigai, signing and checking are resources too:
[`ikigai-sign`](https://github.com/ikigai-rs/ikigai-sign) 0.7.2 binds `urn:sign:sign` to make
a signature and `urn:sign:verify` to check one.

This chapter signs a tic-tac-toe board, checks the signature, and reads the verdict as JSON.
Then it changes one byte of the board and reads the reason the check gives. The code is the
`sign-resource` crate in the tutorial repository.

## Mount the host

The host mounts the signing module beside three resources: the board and the two halves of a
key. A key is a resource the kernel resolves, like any other. Here each half is a fixed PEM
answer; in a real host the private half would come from a secret store.

```rust,ignore
{{#include ../../../../crates/sign-resource/src/lib.rs:space}}
```

The keys are published test keys from RFC 8037 and RFC 8032. Never sign anything real with
them: their private halves are in the RFCs.

## Sign the board

Signing is authority, so `urn:sign:sign` needs the capability `urn:cap:sign`. It takes the
bytes as `in` and the private key's name as `key`:

```rust,ignore
{{#include ../../../../crates/sign-resource/src/lib.rs:sign}}
```

The answer is a small RDF graph in Turtle: the algorithm, the signer's public key, the
signature and the SHA-256 of the signed bytes. The algorithm comes from the key; the caller
never picks it. The graph has no timestamp, and Ed25519 is deterministic, so the same bytes
and key always give the same graph.

## Check the signature

Checking uses only public keys, so `urn:sign:verify` is open: the checker holds no
capability. It takes the bytes as `in`, the graph as `sig`, and the public key's name as
`key`. With `format=json` the verdict is one JSON object:

```rust,ignore
{{#include ../../../../crates/sign-resource/src/lib.rs:verify}}
```

The object has five members:

- `outcome` is `valid` or `invalid`.
- `reason` says why, as a word a program compares: `verified`, `content-hash-mismatch`,
  `signer-mismatch`, `does-not-verify` and a few more.
- `algorithm` is the graph's algorithm.
- `signer` is the key that verified, or `null`.
- `text` is the sentence for people. Without `format=json`, this line is the whole answer.

Compare on `reason`, never on `text`. A reader that meets a reason it does not know reads
`outcome`.

## Run the program

The program reads the board, signs it and checks it. Then it changes the first square from
X to O, one byte, and checks again with the same graph:

```rust,ignore
{{#include ../../../../crates/sign-resource/src/bin/sign.rs:main}}
```

From the tutorial repository's root:

<!-- urn-gate: unbound urn:sign:sha256:6c30a420973cbee74d510784f4e1f113f92568fcb7c310923ff06907785c8cd7 — the subject the signature graph names for itself; it is a node in that graph, not a resource any host binds. -->

```sh
cargo run -p sign-resource
```

```text
X O X
. X O
. . X
@prefix rdf: <http://www.w3.org/1999/02/22-rdf-syntax-ns#> .
@prefix sig: <https://ikigai-rs.dev/ns/sign#> .
<urn:sign:sha256:6c30a420973cbee74d510784f4e1f113f92568fcb7c310923ff06907785c8cd7> rdf:type sig:Signature .
<urn:sign:sha256:6c30a420973cbee74d510784f4e1f113f92568fcb7c310923ff06907785c8cd7> sig:algorithm "Ed25519" .
<urn:sign:sha256:6c30a420973cbee74d510784f4e1f113f92568fcb7c310923ff06907785c8cd7> sig:signer "11qYAYKxCrfVS/7TyWQHOg7hcvPapiMlrwIaaPcHURo=" .
<urn:sign:sha256:6c30a420973cbee74d510784f4e1f113f92568fcb7c310923ff06907785c8cd7> sig:value "pNFyVxt/zhZ2I4mEpR+xiKru7Z0ogSSH2po+Jv0HGR7rWod3NzZBRx9SwyO6dQkTpoGar+PohOcBvGpHHblsBg==" .
<urn:sign:sha256:6c30a420973cbee74d510784f4e1f113f92568fcb7c310923ff06907785c8cd7> sig:contentHash "sha256:ab423938fc571df862ec01b99825be9741f9f452187d14a35d0dcb23940e4bb8" .
{"outcome":"valid","reason":"verified","algorithm":"Ed25519","signer":"11qYAYKxCrfVS/7TyWQHOg7hcvPapiMlrwIaaPcHURo=","text":"valid: signed by 11qYAYKxCrfVS/7TyWQHOg7hcvPapiMlrwIaaPcHURo= (algorithm Ed25519)"}
{"outcome":"invalid","reason":"content-hash-mismatch","algorithm":"Ed25519","signer":null,"text":"invalid: content hash mismatch (signed sha256:ab423938fc571df862ec01b99825be9741f9f452187d14a35d0dcb23940e4bb8, got sha256:b7cd8228259aa8ebbfda307948ac93d4195582c8dbc2a5a8504df4c756c94a4b)"}
reason: content-hash-mismatch
```

The first verdict is `valid`, with the reason `verified`. After one changed byte the board
hashes to a different SHA-256, so the second verdict is `invalid`, with the reason
`content-hash-mismatch`. Its `signer` is `null`, and its `text` names both digests.

## Always do the math

By default the check stops as soon as it knows the answer. Someone who times the answers
could then tell some cases apart, such as a signer the checker knows from one it does not.
`mode=complete` always does the signature math, then gives the same answer. The crate's
`complete_mode_gives_the_same_verdict` test checks that for both of the boards above.

## Sign bare bytes

Use `urn:sign:raw` only when a protocol carries the signature itself, as a JWS, a DPoP proof
or an HTTP Message Signature does: it answers the bare 64 bytes, and `urn:sign:jwk` gives the
public key as a JWK. Bare bytes do not say what they were signed for, so a signature made for
one protocol could be offered to another. That is why they have their own capability,
`urn:cap:sign:raw`, which `urn:cap:sign` does not grant, and why the host must also name each
key that may sign them:

```rust,ignore
{{#include ../../../../crates/sign-resource/src/lib.rs:raw}}
```

## Try it

Run the crate's tests, including the ones for the bare signature, the JWK and the complete
mode:

```text
cargo test -p sign-resource
```
