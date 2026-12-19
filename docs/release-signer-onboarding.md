# Release signer onboarding, rotation and revocation

A release is signed offline by a maintainer's OpenSSH key with `scripts/sign-release.py`. `integration/release-signers` lists who may sign (OpenSSH allowed-signers format) and is **empty on purpose** until a production signer exists. `integration/release-revoked` lists public keys that must never verify. A signature says a listed maintainer approved these bytes; it is not a build attestation or an independent verification. No production signing identity exists or is created by the project's tooling.

## Onboard a production signer (needs the person who will hold the key)

1. On an offline or otherwise controlled machine the signer generates an Ed25519 key with a passphrase, preferably on a hardware token (`ssh-keygen -t ed25519-sk`). The private key never enters this repository, CI or any agent session.
2. The signer sends the **public** key through a channel they control; a second maintainer confirms its fingerprint with them over a second channel.
3. A reviewed change adds `<maintainer email> <key type> <public key>` to `integration/release-signers`. The review records who confirmed the fingerprint.
4. Before the first real release the signer signs a throwaway directory and a second person verifies it with `sign-release.py verify --signers integration/release-signers`.

## Rotate

Add the new key next to the old one (overlap), sign the next release with the new key, and once nothing in circulation depends on the old key remove it in a reviewed change. A release signed only by a removed key no longer verifies against the current list, so keep the old public key in the release record if old releases must stay verifiable.

## Revoke

If a key is lost or suspected, add its public key to `integration/release-revoked` at once, in a reviewed change, and leave it there. `verify` refuses every signature by a revoked key even while the key is still listed as a signer. Then re-sign any release that must stay valid with a good key, and tell the people who hold the old release.

## Rehearsal

`python3 scripts/rehearse-key-rotation.py` walks this procedure with two disposable keys and a synthetic directory: one signer, overlap, rotation, revocation while still listed, a tampered file, and an empty signer list; each outcome is checked. It rehearses the tooling only: it is not a key ceremony, and a development key is never a release signer. The rc.1 and rc.2 development signatures remain development evidence.

## Still outside the project's tooling

The production key, the person who holds it, the fingerprint confirmation, any hardware token, a published signer list and an independent verification of a signed release.
