# PCN Seed Escrow — Architecture

## Scope

Puddingify serves multiple sectors of the entertainment industry. socialCAPITAL is one specialized tool within that ecosystem; PCN Seed Escrow is the Solana escrow component used exclusively by socialCAPITAL.

The Puddingify Creators Network (PCN) is a permissioned Hyperledger Fabric blockchain, not a Solana network. The two blockchain systems serve distinct purposes.

## Logical architecture

```mermaid
flowchart TD
    P["Puddingify — entertainment industry ecosystem"] --> S["socialCAPITAL — creative funding tool"]
    P --> W["Other Puddingify tools and services"]
    S --> F["PCN — permissioned Hyperledger Fabric"]
    S --> E["PCN Seed Escrow — public Solana Devnet"]
    F --> I["Established member and corporate identities"]
    F --> M["Participant designations and milestone workflow"]
    M --> V["Human milestone verifiers"]
    V --> G["PCN Board of Governors"]
    G --> E
    E --> T["Authorized tranches and eligible refunds"]
```

This diagram shows logical responsibilities, not the underlying network topology, exact instruction sequence, or proof of a cryptographic bridge between the two chains.

| Component | Responsibility |
| --- | --- |
| Puddingify | Entertainment industry platform, tools and services |
| PCN / Hyperledger Fabric | Permissioned blockchain identity and participant framework |
| socialCAPITAL | Project pitches, community funding, milestone workflow and reputation-based participation |
| Verifiers | Human review of milestone documentation |
| Board of Governors | Collective authorization of privileged escrow actions |
| Solana escrow program | Custody of campaign test assets, authorized tranche execution and eligible refunds |
| Stripe KYC | Identity verification service for normal socialCAPITAL participation |
| AWS infrastructure | Separate development servers hosting PCN nodes and web/application infrastructure |

## Current development environment

- Four PCN blockchain nodes, hosted on separate AWS server instances.
- Separately hosted AWS web/application infrastructure, including WordPress servers.
- A public Solana Devnet escrow deployment.
- A Squads v4 governance configuration requiring 2-of-3 approvals; its vault holds the escrow's upgrade authority, admin role and release authority.
- An executor service operated by Puddingify, which proposes payouts the PCN ledger marks releasable and carries out those the Board approves; it cannot vote.
- Participant and identity logic implemented within PCN chaincode; KYC enforcement is disabled for the demonstration.

Separate hosting does not by itself establish separate organizational ownership, fault domains or independently controlled signing keys. The stated four nodes are Fabric network nodes; they are not four Solana validators. Their precise peer/orderer roles and endorsement policies are outside the scope of this repository.

## Funding workflow

1. An individual or organization establishes its PCN identity before participation.
2. Eligible members obtain the relevant socialCAPITAL designation and satisfy the applicable identity verification requirements in normal operation.
3. A funding seeker pitches a creative project to fellow PCN members.
4. Funders contribute USDC through Solana to the campaign's escrow.
5. The funding seeker submits documentation for a milestone.
6. Network-selected human verifiers review the evidence.
7. The Board of Governors collectively authorizes an eligible tranche: two governors approve the Squads proposal for it on Solana.
8. The Solana program executes the authorized transaction under its on-chain constraints. Eligible refunds follow the program's refund rules.

The demonstration uses Devnet test assets, not real funds. This is a logical workflow: source verification of the Solana component does not prove Fabric identity enforcement, the randomness of verifier selection, the correctness of milestone reviews or that these prerequisites are independently enforced by Solana. Those assertions require separate PCN and integration evidence.

## Production direction

| Component | Demonstration | Proposed expansion |
| --- | --- | --- |
| PCN network | Four nodes | Approximately 100 nodes |
| Escrow governance | 2-of-3 | Potentially 5-of-12 or a larger configuration |
| Solana deployment | Devnet | Production environment subject to readiness and review |
| Identity verification | KYC enforcement disabled for demo | Normal verification requirements enforced |

These are development objectives, not committed production specifications. A larger node count or different threshold does not alone establish stronger security; organizational independence, member permissions, key custody, fault tolerance and upgrade controls must also be evaluated.

## Open-source infrastructure

Hyperledger Fabric is licensed under Apache License 2.0. Puddingify's independently developed proprietary software is separately licensed. See [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) and [LICENSE](../LICENSE).

[Return to README](../README.md)
