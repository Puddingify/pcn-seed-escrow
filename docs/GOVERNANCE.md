# PCN Seed Escrow — Governance

## Established blockchain identities

Individuals and corporations establish blockchain identities on the Puddingify Creators Network (PCN) before participating in socialCAPITAL. PCN is powered by Hyperledger Fabric.

All four socialCAPITAL participant designations are subject to identity verification requirements in normal operation, including KYC through Stripe. KYC enforcement is disabled for the live demonstration; the associated logic is already implemented in PCN chaincode, and the Solana escrow has a one-way KYC switch (`enable_kyc`) that only the escrow admin, the Board, can turn on and that no instruction can turn off. This does not demonstrate production enforcement of identity verification.

## Participant designations

| Designation | Responsibility |
| --- | --- |
| FUNDERS | PCN members contributing USDC through Solana to support creative projects; funding is reputation-based, not designed to confer a financial investment return. |
| SEEKING FUNDING | PCN members pitching and seeking funding for creative projects, including film, music and literature. |
| TEAM MEMBERS | PCN members familiar with or associated with the member seeking funding. |
| VERIFIERS | Identified natural persons selected randomly by the network to review documentation submitted by the funding seeker at each milestone before tranche authorization. |

## PCN Board of Governors

The Board is a separate governance body, not a fifth participant designation. Governors are identified natural persons independent of one another, assigned to PCN-registered corporations and organizations such as law firms, agencies, unions and performing rights organizations (PROs).

The current demo governance uses Squads v4 with three voting governors and a threshold of two approvals. The multisig has a fourth member, Puddingify's executor service, which may create and execute proposals but cannot vote.

**Every creator tranche payout, privileged escrow settings change and deployed program code upgrade requires approval from two of the three governors under the current configuration.**

| Authority | Controls | Demo threshold |
| --- | --- | --- |
| Upgrade authority | Replacement of deployed escrow program code | 2-of-3 |
| Escrow admin | Privileged configuration changes, including designation of the release authority and registrar | 2-of-3 |
| Release authority | Creator tranche payouts and network-initiated campaign cancellations | 2-of-3 |

All three roles are held by the same Squads vault, `Ajy1Eeqa5ba73HG25e1SGhwxozJMtJaCipoQM6ka21mA` (vault index 0 of multisig `CpKxNLeiTBqTtjcwKc8YFt9MokBvj59imBjZNJGGafjQ`). The release authority was moved to this vault on 19 December 2026 by a Board proposal approved by two governors ([proposal](https://explorer.solana.com/tx/2cst2AfDZnCvZ2LY1pAPwRQKC33vmuonTUQ5dePLH7TN6aL3j7HsePnZ7nbxaCLwrJcRdHA9BoyZftSgBZx1UpbV?cluster=devnet), [execution](https://explorer.solana.com/tx/7JfsssFqVgN5hJV5hgueq8VCTi5nN8bpknC6t18qnbK4NK4FdhdBBAKdNC84jcTLfhX82x1yUQ14GhkVLTnmumB?cluster=devnet)); before that date payouts were signed by a single executor key. These are claims to check against live accounts; [VERIFICATION.md](VERIFICATION.md) lists the addresses and how to decode them.

Because one vault holds all three powers, any approved proposal could in principle contain any of them. Governors therefore review what each proposal actually does before approving; Puddingify's governor page decodes every proposal from Solana in the governor's own browser and allows approval of a payout only when it is exactly the escrow's payout instruction for a stage the PCN ledger lists as releasable.

The registrar is a designated authority whose assignment is controlled by the escrow admin; this document does not assert unverified details about its instruction permissions.

## Milestone review and tranche release

Human verification and governance approval are distinct duties:

1. The funding seeker submits milestone documentation.
2. Network-selected human verifiers review it, the project team signs off, and an objection window passes; the PCN ledger then lists the stage as releasable.
3. Puddingify's executor service creates a Squads proposal containing the escrow's payout instruction for that stage.
4. Two of the three governors approve it on Solana, each from their own wallet. A governor who created the pitch, is on its team, has funds in it or was one of its verifiers does not vote on it; Puddingify's governor page and the PCN ledger enforce this, but Solana itself cannot.
5. The executor service carries out the approved proposal, and the escrow program pays subject to its on-chain constraints.

If governors reject a payout instead, each records a signed reason on the PCN ledger (only the reason's fingerprint is stored there). When two governors have rejected it, the stage returns to the funding seeker and its verifiers, exactly as a verifier rejection would; funds stay in escrow until a new payout is approved.

The Solana program's destination restrictions apply even to authorized releases. The escrow code alone does not establish that the Fabric review process was completed correctly or that the evidence was genuine.

## Permissionless refunds

Eligible refunds for failed or cancelled campaigns can be submitted by anyone, without additional approval from governors. The funds may only go to a token account owned by the recorded backer, subject to the deployed program's rules.

A campaign can be cancelled by its creator or by the release authority (the Board). The Board's authority to cancel a campaign is distinct from the permissionless execution of eligible refunds.

## Governance trust model

The program is upgradeable and its privileged settings can change. Under the stated configuration, a single governor cannot authorize protected actions alone. This property depends on the active Squads member permissions, threshold, configuration authority, vault mapping and escrow role assignments, as well as the absence of alternative privileged paths.

The Board's collective powers are substantial: an authorized upgrade can alter program logic and an authorized configuration change can replace assigned authorities. The governance model is not immutable or trustless. Independent key custody, separation of control, operational security and safeguards for changes to multisig configuration are essential.

## Future governance

Puddingify plans to expand the current development governance beyond three signatories, potentially using at least 12, majority (7) to approve. This is a proposed direction, not a finalized policy. Before any production deployment, Puddingify also intends to move the upgrade authority and escrow admin to a separately governed multisig with a time lock, so that pending upgrades and settings changes are publicly visible before they can take effect, while payouts remain with the Board vault. To allow a fast response to an incident, the escrow is also intended to gain an emergency pause that the Board can use without waiting; it could stop new campaigns, contributions and payouts, but could not move funds, change settings or upgrade the program. The four-node PCN development network is also intended to expand to approximately 100 nodes.

## Independent review

Public Solana evidence can establish program metadata, the current designated authorities and accessible multisig account configuration. It cannot establish the corporate independence, verified identities or integrity of the human signatories solely from wallet addresses.

See [VERIFICATION.md](VERIFICATION.md) for the checks and [ARCHITECTURE.md](ARCHITECTURE.md) for system boundaries.
