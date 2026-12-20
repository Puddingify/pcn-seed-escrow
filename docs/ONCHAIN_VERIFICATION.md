# Independent Solana Devnet verification snapshot

> **Updates from Puddingify (20 December 2026).** The snapshot below is reproduced exactly as the reviewer wrote it on 18 December 2026. These updates are Puddingify's statements, not part of the independent review; please check them yourself.
>
> - **Release authority (finding 5):** no longer the direct signer `F3tzFb3NarnsvJha753PpMYVXfoWHwYqxfWoJLNwPwTi`. On 19 December 2026 a Board proposal approved by two of the three voting governors set it to the Board vault `Ajy1Eeqa5ba73HG25e1SGhwxozJMtJaCipoQM6ka21mA` ([proposal](https://explorer.solana.com/tx/2cst2AfDZnCvZ2LY1pAPwRQKC33vmuonTUQ5dePLH7TN6aL3j7HsePnZ7nbxaCLwrJcRdHA9BoyZftSgBZx1UpbV?cluster=devnet), [execution](https://explorer.solana.com/tx/7JfsssFqVgN5hJV5hgueq8VCTi5nN8bpknC6t18qnbK4NK4FdhdBBAKdNC84jcTLfhX82x1yUQ14GhkVLTnmumB?cluster=devnet)). Payouts can now execute only through approved Squads proposals. Check the Config account at offset 40.
> - **Source and build (finding 6, remaining checks 1–2):** the exact source commit (`0361f26622c4a0b4d499c8d0a7164b9c8538d56f`), Cargo.lock, Solana Verify version (0.6.1) and build image digest are published in [VERIFICATION.md](VERIFICATION.md). Puddingify rebuilt that commit and obtained the expected fingerprint `e8ebdedc…`, including from a fresh public clone on 20 December 2026. An independent rebuild has not yet been reported.
> - **Config schema (remaining check 3):** the field order is declared in `programs/pcn-seed-escrow/src/lib.rs` (admin, release authority, registrar, USDC mint, USDT mint, treasury, fee, KYC flag) and matches the offsets the reviewer decoded. The USDC and USDT fields both hold the devnet test USDC mint because only USDC is used.
> - **Repository access (finding 6):** the repository has been public since 20 December 2026; the reviewer's 404 was because it was still private on 18 December 2026.

**Date:** 2026-12-18 (UTC)  
**Method:** Read-only JSON-RPC requests to https://api.devnet.solana.com with finalized commitment; local decoding and hashing of public account bytes. No wallet, signing, transaction submission or changes to the deployment were required.

## Executive findings

- The deployed escrow program is executable and has the reported upgrade authority.
- The published SHA-256 fingerprint exactly matches the deployed bytecode using Solana Verify's trailing-zero normalization.
- The upgrade authority is Squads vault 0, independently derived from the verified multisig account. The same vault is recorded as escrow admin.
- The multisig threshold is two votes; three members may vote. A fourth member can initiate and execute but not vote. Thus the threshold is correctly described as two of three voting members, not three total account members.
- The release authority is a different direct signer, also the non-voting Squads member. Successful direct releases were observed. On-chain two-vote enforcement for every payout has not been demonstrated.
- GitHub returned HTTP 404 for an unauthenticated request to the reported repository and for its reported main-branch source file. It may be private, not yet published or use a different URL. No source rebuild or audit was completed.

## Deployment evidence

| Field | Independent result |
| --- | --- |
| Program ID | `G739HKujVFdpaf4iU3LHzPwjZ7nN34uDKF6u3ZAMQ45i` |
| Loader | `BPFLoaderUpgradeab1e11111111111111111111111` |
| Executable | true |
| ProgramData | `521d89t59GEvCtRx4mexB2p7NYM4m1sMXeXHUFPR3Qh4` |
| Last deployed slot | 525223886 |
| Upgrade authority | `Ajy1Eeqa5ba73HG25e1SGhwxozJMtJaCipoQM6ka21mA` |
| ProgramData size | 551149 bytes (including metadata and bytecode allocation) |
| Program data RPC context slot | 534456901 |
| SHA-256 (normalized deployed bytecode) | `e8ebdedc15292141d6db69ccaeca814d3292d3e5be77929f617567b431962b1d` |
| Expected fingerprint | Exact match |

The upgradeable loader stores program metadata in the first 45 bytes of ProgramData. I removed the metadata and trailing zero bytes before calculating SHA-256, consistent with the upstream [Solana Verify source](https://github.com/Ellipsis-Labs/solana-verifiable-build/blob/master/src/main.rs) functions get_program_hash and get_binary_hash. This is a computation on the live deployed bytecode, not a locally rebuilt source executable.

[Program Explorer](https://explorer.solana.com/address/G739HKujVFdpaf4iU3LHzPwjZ7nN34uDKF6u3ZAMQ45i?cluster=devnet) · [ProgramData Explorer](https://explorer.solana.com/address/521d89t59GEvCtRx4mexB2p7NYM4m1sMXeXHUFPR3Qh4?cluster=devnet)

## Squads v4 evidence

| Field | Decoded result |
| --- | --- |
| Squads v4 program | `SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf` |
| Multisig account | `CpKxNLeiTBqTtjcwKc8YFt9MokBvj59imBjZNJGGafjQ` |
| Account owner | Squads v4 program above |
| Account discriminator | `e07479ba44a14fec` (Anchor Multisig) |
| Vault address | `Ajy1Eeqa5ba73HG25e1SGhwxozJMtJaCipoQM6ka21mA` |
| Vault index and bump | 0; 253 |
| Threshold | 2 |
| Total members | 4 |
| Voting members | 3 |
| Configuration authority | `11111111111111111111111111111111` (default public key; autonomous multisig) |
| Time lock | 0 seconds |
| RPC context slot | 534457099 |

Permissions are decoded as bit flags from the [upstream Squads Multisig source](https://github.com/Squads-Protocol/v4/blob/main/programs/squads_multisig_program/src/state/multisig.rs): initiate = 1, vote = 2, execute = 4.

| Public member key | Mask | Initiate | Vote | Execute |
| --- | --- | --- | --- | --- |
| `B721YCRNqWqyJLcxGArtkwxfBhdjH6SdRipimMayFH5C` | 7 | Yes | Yes | Yes |
| `EBHdDoVrcwHffqjnoDSuPRmAQRfGe1hoJAsV2fZ4T5PX` | 7 | Yes | Yes | Yes |
| `H3HkeqD9ZzWZBZoGVaJtYtUFcYfMbw5ppDBsNKtXKToR` | 7 | Yes | Yes | Yes |
| `F3tzFb3NarnsvJha753PpMYVXfoWHwYqxfWoJLNwPwTi` | 5 | Yes | No | Yes |

The vault was independently derived from the Squads program and seeds consisting of "multisig", the multisig account public key, "vault" and vault index 0. The resulting address matches the upgrade authority. The multisig account was also independently derived from its stored create key. A default configuration authority means configuration changes follow multisig voting under the upstream design; no time lock is configured. See [Squads account reference](https://docs.squads.so/main/development/reference/accounts).

[Multisig configuration account](https://explorer.solana.com/address/CpKxNLeiTBqTtjcwKc8YFt9MokBvj59imBjZNJGGafjQ?cluster=devnet)

## Escrow configuration and direct release evidence

The escrow program owns a 204-byte Anchor Config account, `BFEdrqoMQehxBYBNW4cz4io2hFyLrAZunznD3RG57R3m`, retrieved at finalized RPC context slot 534457007. Its discriminator matches SHA-256("account:Config")[0:8].

| Byte offset in Config | Public key | Interpretation |
| --- | --- | --- |
| 8 | `Ajy1Eeqa5ba73HG25e1SGhwxozJMtJaCipoQM6ka21mA` | Admin, corroborated by AcceptAdmin transaction |
| 40 | `F3tzFb3NarnsvJha753PpMYVXfoWHwYqxfWoJLNwPwTi` | Release signer, corroborated by ReleaseTranche |
| 72 | `DyAE5E2FfVHwRL6hafqNTvEmUjihE8Scfq27rQMxqDoJ` | Likely registrar, corroborated by IssueMemberPass |
| 104 and 136 | `4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU` | Same observed Devnet mint at both offsets; exact field names unconfirmed |
| 168 | `DR1DsEeTJEVBUrNqgDT1DJN3CUMGYRSd8WonH6Gteg3e` | Likely treasury, corroborated by release token account owner |

Field interpretations were corroborated using transactions; source/IDL access is still required to confirm exact schema, authority checks and meanings of all fields.

Public transaction evidence:

| Evidence | Finalized slot | Explorer |
| --- | --- | --- |
| SetAuthorities (data includes release and registrar keys in Config) | 524835744 | [Transaction](https://explorer.solana.com/tx/3W6myKt4dQMUVNXewsznid3vn82yTYxSbYCFbQTHgBXWKbXywrX5zPDr23GDVbSBpywy15mLVDGttLB9x4XCyuQK?cluster=devnet) |
| Squads VaultTransactionExecute invoking AcceptAdmin | 525255392 | [Transaction](https://explorer.solana.com/tx/3LqgtUR9rKjDKYjmnqXahp8ES6aoFVrFsTNRk19rArzYG9f5mf9zmwxPNQ3NdkuUxY1nidEPHx8bQg5eHVTVPUkA?cluster=devnet) |
| Transfer program upgrade authority to published vault | 525256012 | [Transaction](https://explorer.solana.com/tx/33PmpfXGBZpfrunmbQMoGcFjCiBWonqVvQQhd5ofojR186zGqzbKTZz1zjCQDf4J7VVuazaysd7hrUZukj77hYi3?cluster=devnet) |
| Direct ReleaseTranche | 532668349 | [Transaction](https://explorer.solana.com/tx/2P7EN8j7o4FBvcnVkbb6XPns3UBFzKC6DRhAtiyCTZJHVfY1immhzuT8jBacwJT2MZJbxFaAmAJuLncVoHbs2f6A?cluster=devnet) |
| Direct ReleaseTranche | 533845952 | [Transaction](https://explorer.solana.com/tx/2u58ftWHJKmeGbCwUoG8oN916ee4BtG7nwdKxRq4f63nxnYoa5bAcghShjTeoep3zsFat4suoSpqYPpfZnjZAGgr?cluster=devnet) |

The two direct releases succeeded with the release wallet as the sole transaction signer and without Squads invocation. This documents the observed execution path, not proof that no earlier or off-chain approval occurred. It does not establish that two governors must authorize every release on-chain.

## Remaining checks

- Publish or provide the exact source commit, source code/IDL, Cargo.lock, Solana Verify version and build image.
- Reproduce the source build and compare to the confirmed deployed hash.
- Confirm the exact Config field schema, all instruction access constraints, and whether the intended PCN milestone approvals are independently enforced before release.
- Confirm the current identity, corporate independence and key custody of the three human voting signatories separately.
- If two governor approvals are intended to be enforced by Solana itself for all tranche payouts, review the release authority assignment and supported governance execution workflow with the development team. Do not claim on-chain multisig enforcement until this is verified.
- Recheck all slots and configuration immediately before the live demo; the program is upgradeable and settings can change.

This is an independent read-only public-account snapshot, not a security audit, production-readiness assessment or verification of the permissioned Fabric network.
