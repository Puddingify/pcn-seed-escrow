# PCN Seed Escrow

> Copyright © 2026 Puddingify. All rights reserved.
> Proprietary, source-available software published for independent review and verification. See [LICENSE](LICENSE).

**Development deployment — Solana Devnet.** This repository accompanies Puddingify's live technical demonstration. It documents test infrastructure, not a production launch or an invitation to send real funds.

## Overview

Puddingify is a multi-sector entertainment industry ecosystem providing tools, services and infrastructure for creative industries. The Puddingify Creators Network (PCN) is its permissioned blockchain network, powered by Hyperledger Fabric.

PCN Seed Escrow is a Solana program used exclusively by **socialCAPITAL**, one of Puddingify's tools. Eligible PCN members can pitch creative projects (including film, music, literature and other creative works) to other PCN members and seek funding in USDC.

Contributions are held in campaign-specific escrow accounts and paid to the creator in authorized tranches following milestone review and governance approval, or refunded under the program's rules. socialCAPITAL is designed around reputation-based participation rather than financial investment returns; funders are not offered a financial return on their contributions. Refunds are distinct from investment returns.

This repository publishes the Solana escrow component, not the entirety of Puddingify, socialCAPITAL or PCN.

## Development deployment

| Field | Current demonstration configuration |
| --- | --- |
| Network | Solana Devnet |
| Program ID | `G739HKujVFdpaf4iU3LHzPwjZ7nN34uDKF6u3ZAMQ45i` |
| Upgrade authority, escrow admin and release authority | `Ajy1Eeqa5ba73HG25e1SGhwxozJMtJaCipoQM6ka21mA` (the Board's Squads vault) |
| Privileged governance | PCN Board of Governors, Squads v4, 2 of 3 voting Governors |
| Build toolchain (reported) | Solana 2.2.20; Anchor 0.31.3 |
| Expected program fingerprint (SHA-256) | `e8ebdedc15292141d6db69ccaeca814d3292d3e5be77929f617567b431962b1d` |
| Permissioned PCN network | Four Hyperledger Fabric nodes on separate AWS servers |

[Inspect the program on Solana Explorer (Devnet)](https://explorer.solana.com/address/G739HKujVFdpaf4iU3LHzPwjZ7nN34uDKF6u3ZAMQ45i?cluster=devnet)

The demonstration uses Devnet test assets. The current configuration is not the finalized production architecture. Puddingify anticipates expanding PCN to approximately 100 nodes and governance to a configuration such as 5-of-12 or more, subject to development and review.

## Identity and milestone governance

Individuals and corporations establish their PCN blockchain identities before taking part in socialCAPITAL. The four participant designations are **FUNDERS**, **SEEKING FUNDING**, **TEAM MEMBERS** and **VERIFIERS**. Identity verification through Stripe KYC is required for normal participation; the KYC enforcement pathway already implemented in PCN chaincode is disabled for this demonstration. The Solana escrow carries its own KYC switch: once the Board turns it on (`enable_kyc`, a 2-of-3 decision), only wallets whose member pass is marked KYC-verified can open a campaign or contribute, and the program has no instruction to turn it off again. It is off on Devnet; anyone can read its state in the escrow's Config account (see [VERIFICATION.md](docs/VERIFICATION.md)).

Network-selected human verifiers review milestone documentation. Separately, identified governors affiliated with distinct PCN-registered organizations authorize eligible releases, each from their own wallet.

The Board controls the escrow program's three privileged authorities:

- **Upgrade authority:** replacing deployed program code.
- **Escrow admin:** changing privileged settings, including the release authority and registrar.
- **Release authority:** releasing a creator tranche or cancelling a campaign.

**Every creator tranche payout, privileged escrow settings change and deployed program code upgrade requires approval from two of the three governors under the current configuration.** Since 19 December 2026 the release authority is the Board's Squads vault, so a payout can only execute as a Squads proposal that two governors have approved on Solana ([proposal](https://explorer.solana.com/tx/2cst2AfDZnCvZ2LY1pAPwRQKC33vmuonTUQ5dePLH7TN6aL3j7HsePnZ7nbxaCLwrJcRdHA9BoyZftSgBZx1UpbV?cluster=devnet), [execution](https://explorer.solana.com/tx/7JfsssFqVgN5hJV5hgueq8VCTi5nN8bpknC6t18qnbK4NK4FdhdBBAKdNC84jcTLfhX82x1yUQ14GhkVLTnmumB?cluster=devnet)). Eligible backer refunds are permissionless and do not require additional governor approval. A campaign's creator may also cancel their own campaign; what remains in escrow is then refunded to backers pro rata.

A fourth Squads member, Puddingify's executor service, may create and carry out proposals but cannot vote. It proposes each payout the PCN ledger has marked releasable and executes it only after two governors approve.

See [GOVERNANCE.md](docs/GOVERNANCE.md) for the trust model and [ARCHITECTURE.md](docs/ARCHITECTURE.md) for the distinction between the two blockchain layers.

## On-chain security invariants

The following properties describe the published implementation and should be checked against `programs/pcn-seed-escrow/src/lib.rs` and the deployed configuration:

- A stage payment can only go to a token account owned by the recorded campaign creator (`Release` accounts, `WrongDestination` error).
- The platform fee can only go to a token account owned by the treasury recorded in the program configuration.
- A refund can only go to a token account owned by the backer recorded on that contribution (`Refund` accounts).
- Only the configured release authority (currently the Board's Squads vault) may release a stage. A campaign may be cancelled only by its creator or by the release authority.
- Anyone may submit an eligible refund for a failed or cancelled campaign.
- Only the designated upgrade authority may authorize an upgrade of the currently deployed program.

The program is upgradeable. Approved upgrades and changes to its configuration can change the program's behavior or trust assumptions.

## Verify it yourself

The quickest read-only check retrieves the deployed program fingerprint:

```bash
solana-verify get-program-hash -u devnet G739HKujVFdpaf4iU3LHzPwjZ7nN34uDKF6u3ZAMQ45i
```

For installation, source-to-bytecode comparison, commit-specific builds and governance account inspection, follow [VERIFICATION.md](docs/VERIFICATION.md).

A matching build is evidence of source-to-bytecode correspondence. It is not an audit, a guarantee of fund safety, confirmation of the permissioned PCN's internal state, or proof of production readiness.

## Documentation

- [DEMONSTRATION.md](docs/DEMONSTRATION.md) — companion for live demo attendees.
- [ARCHITECTURE.md](docs/ARCHITECTURE.md) — system boundaries and component responsibilities.
- [GOVERNANCE.md](docs/GOVERNANCE.md) — identities, participants, milestone review and multisignature authorities.
- [VERIFICATION.md](docs/VERIFICATION.md) — independent build and deployment checks.
- [ONCHAIN_VERIFICATION.md](docs/ONCHAIN_VERIFICATION.md) — Independent on-chain verification of the deployed program fingerprint, multisignature governance, privileged authorities and supporting transaction evidence.
- [SECURITY.md](SECURITY.md) — private vulnerability and discrepancy reporting.
- [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) — third-party licensing and attribution.

## License

The Puddingify-owned software in this repository is proprietary and source-available for review and verification only. It is not open-source software. Third-party components retain their respective licenses. See [LICENSE](LICENSE).

Security reports: security@puddingify.com, or **Report a vulnerability** on this repository's Security tab (see [SECURITY.md](SECURITY.md)).
Licensing: legal-admin@puddingify.com
