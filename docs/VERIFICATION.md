# PCN Seed Escrow — Independent Verification

## Scope

This document enables technical observers to independently compare the published Solana program source with the program deployed for the socialCAPITAL live demonstration. These checks are read-only apart from local downloads and compilation; no wallet connection, deployment or transaction signing is necessary for the manual verification procedure.

## Published deployment reference

| Field | Value |
| --- | --- |
| Network | Solana Devnet |
| Program ID | `G739HKujVFdpaf4iU3LHzPwjZ7nN34uDKF6u3ZAMQ45i` |
| Source repository | https://github.com/Puddingify/pcn-seed-escrow |
| Program library | `pcn_seed_escrow` |
| Reported build toolchain | Solana 2.2.20; Anchor 0.31.3 |
| Expected fingerprint (SHA-256) | `e8ebdedc15292141d6db69ccaeca814d3292d3e5be77929f617567b431962b1d` |
| Exact source commit | `0361f26622c4a0b4d499c8d0a7164b9c8538d56f` |
| Last deployment slot | 525223886 |
| Solana Verify version | 0.6.1 |
| Build image and digest | `solanafoundation/solana-verifiable-build@sha256:a1c0d5899ee0ffc81412428760662d9ba4643c2003ec3a92ab6f75a6e2e52a1b` |

Puddingify reproduced this build on 18 December 2026 from commit `0361f26622c4` with Solana Verify 0.6.1 and the image above (`solana-verify build --library-name pcn_seed_escrow`); `solana-verify get-executable-hash` returned the expected fingerprint. The reference values are published deployment information, not a record of an independent verification result. The source commit, tooling version and build image should be recorded for repeatable historical verification. Retain the dependency lockfile and any required build configuration in the public source.

## Requirements

- Git
- Rust and Cargo
- [Docker](https://docs.docker.com/get-docker/)
- [Solana Verify](https://github.com/Ellipsis-Labs/solana-verifiable-build)
- Solana CLI (for inspecting deployment metadata)

Install Solana Verify (prefer the exact confirmed version used for the deployment when available):

```bash
cargo install solana-verify --locked
solana-verify --version
```

Run Docker and ensure that the verified build environment supports the image architecture. Review downloaded code and build dependencies before execution. Build in an isolated environment without secrets or production wallet keys.

## Method 1 — Manual verification (recommended)

### Step 1: Record the deployed program hash

```bash
solana-verify get-program-hash -u devnet \
  G739HKujVFdpaf4iU3LHzPwjZ7nN34uDKF6u3ZAMQ45i
```

The returned fingerprint is expected to match the published reference for this deployment.

### Step 2: Obtain the source code

```bash
git clone https://github.com/Puddingify/pcn-seed-escrow
cd pcn-seed-escrow
git rev-parse HEAD
```

Record the commit hash. Once the exact deployment source commit is published, check it out before building:

```bash
git checkout --detach <SOURCE_COMMIT>
```

Replace the placeholder with the published commit hash, `0361f26622c4a0b4d499c8d0a7164b9c8538d56f` for the current deployment.

### Step 3: Reproduce the build

From the workspace root:

```bash
solana-verify build --library-name pcn_seed_escrow
```

The expected executable is `target/deploy/pcn_seed_escrow.so`. Record the build image and Solana Verify version; use the same pinned image and options as the documented deployment where applicable.

### Step 4: Calculate the local executable fingerprint

```bash
solana-verify get-executable-hash target/deploy/pcn_seed_escrow.so
```

### Step 5: Compare the values

Both results are expected to equal the following reference fingerprint for the documented deployment:

```text
e8ebdedc15292141d6db69ccaeca814d3292d3e5be77929f617567b431962b1d
```

Use the Solana Verify hash commands rather than assuming that an arbitrary file-hashing command applies the same procedure. Recheck the on-chain hash and deployment metadata after compilation in case an upgrade took place during verification.

## Method 2 — Repository verification

The following command is based on the repository's reported build layout:

```bash
solana-verify verify-from-repo -u devnet \
  --program-id G739HKujVFdpaf4iU3LHzPwjZ7nN34uDKF6u3ZAMQ45i \
  https://github.com/Puddingify/pcn-seed-escrow \
  --library-name pcn_seed_escrow
```

For a pinned verification, add `--commit-hash 0361f26622c4a0b4d499c8d0a7164b9c8538d56f`. If the tool requires a different workspace layout, use the appropriate `--mount-path` based on the repository's Cargo configuration. Check `solana-verify verify-from-repo --help` for the installed version and build-image options.

Decline any prompt to upload verification data on-chain; observers only need the local comparison, not an on-chain verification submission. Use Method 1 if the installed CLI requires signing or other on-chain changes.

Reference: [Solana verified builds documentation](https://solana.com/developers/docs/programs/verified-builds).

## Verify the Board's three escrow authorities

### Upgrade authority

```bash
solana program show G739HKujVFdpaf4iU3LHzPwjZ7nN34uDKF6u3ZAMQ45i --url devnet
```

Compare the displayed authority with the published value and record the last deployed slot:

```text
Ajy1Eeqa5ba73HG25e1SGhwxozJMtJaCipoQM6ka21mA
```

[Solana Explorer — program metadata](https://explorer.solana.com/address/G739HKujVFdpaf4iU3LHzPwjZ7nN34uDKF6u3ZAMQ45i?cluster=devnet)

### Escrow configuration and Squads governance

| Field | Published reference |
| --- | --- |
| Upgrade authority vault | `Ajy1Eeqa5ba73HG25e1SGhwxozJMtJaCipoQM6ka21mA` |
| Escrow configuration account | `BFEdrqoMQehxBYBNW4cz4io2hFyLrAZunznD3RG57R3m` (PDA of seed `config`) |
| Escrow admin address | `Ajy1Eeqa5ba73HG25e1SGhwxozJMtJaCipoQM6ka21mA` (Board vault) |
| Release authority address | `Ajy1Eeqa5ba73HG25e1SGhwxozJMtJaCipoQM6ka21mA` (Board vault, since 19 December 2026: [proposal](https://explorer.solana.com/tx/2cst2AfDZnCvZ2LY1pAPwRQKC33vmuonTUQ5dePLH7TN6aL3j7HsePnZ7nbxaCLwrJcRdHA9BoyZftSgBZx1UpbV?cluster=devnet), [execution](https://explorer.solana.com/tx/7JfsssFqVgN5hJV5hgueq8VCTi5nN8bpknC6t18qnbK4NK4FdhdBBAKdNC84jcTLfhX82x1yUQ14GhkVLTnmumB?cluster=devnet)) |
| Registrar address | `DyAE5E2FfVHwRL6hafqNTvEmUjihE8Scfq27rQMxqDoJ` |
| Treasury address | `DR1DsEeTJEVBUrNqgDT1DJN3CUMGYRSd8WonH6Gteg3e` |
| Devnet token mint address | `4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU` (devnet test USDC; the Config's USDC and USDT fields both hold it, because only USDC is used) |
| Squads program and multisig configuration account address(es) | `SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf`; multisig `CpKxNLeiTBqTtjcwKc8YFt9MokBvj59imBjZNJGGafjQ` |
| Vault index(es) for privileged roles | 0 for all three roles |
| Stated approval threshold | 2 of 3 voting members; a fourth member (the executor service, `F3tzFb3NarnsvJha753PpMYVXfoWHwYqxfWoJLNwPwTi`) may initiate and execute but not vote |
| Squads configuration authority / separate administrative controls | None (default key): member and threshold changes require a multisig vote; time lock 0 |

Use the published source/IDL and live escrow configuration account to decode the admin, release authority, registrar, treasury and token mint fields as applicable. With the Solana CLI:

```bash
solana account BFEdrqoMQehxBYBNW4cz4io2hFyLrAZunznD3RG57R3m --url devnet --output json
```

After the 8-byte account discriminator, the `Config` fields are 32-byte public keys in this order: admin, release authority, registrar, USDC mint, USDT mint, treasury; then the fee in basis points (u16, bytes 200–201) and the KYC flag (bool, byte 202: `0` = KYC not yet required, as on Devnet; `1` = required, which cannot be undone), as declared in `programs/pcn-seed-escrow/src/lib.rs`. Verify each privileged role against the corresponding Squads vault. The vault address alone does not prove the underlying approval threshold.

Using compatible Squads v4 account tooling, inspect the multisig configuration account(s) and confirm:

- The number of members, threshold and applicable member permissions.
- The configuration authority, including whether it can change members or threshold independently.
- The derivation and index of each relevant vault, and that they match the escrow authorities.
- Any alternate privileged paths under the escrow program and multisig configuration.

See [Squads v4 account documentation](https://docs.squads.so/main/development/reference/accounts), [multisig security considerations](https://docs.squads.so/main/additional-resources/key-aspects-of-using-a-multisig), and the [Squads v4 source and audit reports](https://github.com/Squads-Protocol/v4).

The stated allocation of all three authorities to the Board is a claim to check against source and live accounts, not a conclusion derived solely from the upgrade authority address.

## Verification record

| Field | Observer's record |
| --- | --- |
| Date and time (UTC) | |
| Network and program ID | |
| Source commit | |
| Last deployed slot | |
| Solana Verify version | |
| Build image/digest and options | |
| Deployed fingerprint | |
| Compiled fingerprint | |
| Upgrade authority | |
| Escrow admin | |
| Release authority | |
| Multisig threshold and permissions | |
| Configuration authority | |
| Result and discrepancies | |

## If verification fails

A mismatch means the selected build and deployed bytecode have not been shown to match. Investigate the selected commit, build image, dependency lockfile, toolchain, library name, network, deployment changes and source differences. Do not treat a mismatch as a successful verification or automatically attribute it to a security incident.

Report unexplained discrepancies privately as described in [SECURITY.md](../SECURITY.md): security@puddingify.com, or **Report a vulnerability** on the repository's Security tab.

## Limitations

Matching program fingerprints establish correspondence of the selected compiled source and deployed bytecode under the verification procedure at the time checked. This does not independently establish:

- Security audit completion, absence of vulnerabilities or correctness of all instructions.
- Validity of human evidence or identities; the correctness of Fabric chaincode, verifier selection or KYC logic.
- The integrity of off-chain systems, the economic or legal suitability of the funding model, or production readiness.
- The correctness of every live configuration, the independence of signatories, or the security of future upgrades.

Repeat verification after upgrades and recheck privileged configuration periodically.

[Return to README](../README.md)
