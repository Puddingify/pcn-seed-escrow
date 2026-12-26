# Security Policy — PCN Seed Escrow

PCN Seed Escrow is a proprietary, source-available Solana program used by Puddingify's socialCAPITAL tool. The documented deployment is on **Solana Devnet** and is intended for development and demonstration, not real-money production use. No security audit or production-readiness certification is represented by this policy.

We welcome independent review and good-faith security research. This policy explains how to report what you find, what testing is authorized, and how we protect researchers who follow it.

Puddingify's organization-wide security policy is published at https://puddingify.com/security-policy/. For this repository, this file takes precedence.

## Report a vulnerability or discrepancy

Use either private channel:

1. **GitHub:** open this repository's **Security** tab and choose **Report a vulnerability**. This creates a private advisory that only you and Puddingify's maintainers can see.
2. **Email:** security@puddingify.com, subject `[SECURITY] PCN Seed Escrow — Vulnerability Report`.
   Encrypt sensitive details with our PGP key: https://puddingify.com/.well-known/security-pgp.asc
   Fingerprint: `AA92EB1E3278A9F8931B20B52A598F9F5938B49D`

Please do not report security issues in public GitHub issues, discussions or social media.

Where available, include:

- A clear description of the issue and its potential impact.
- Affected source commit, instruction or file.
- Affected network, program ID and deployment slot.
- Relevant public transaction signatures or reproducible build hashes.
- Reproduction steps from an authorized environment (see [How to test](#how-to-test)).
- Possible remediation, if known.

Do not send private keys, seed phrases, credentials, identity documents, personal records or other sensitive information.

## What happens next

| Step | Our commitment |
|---|---|
| Acknowledgement | Within **3 business days** of your report |
| Initial assessment | Within **10 business days**, including whether we accept the issue and its severity |
| Updates | At least every **14 days** until the issue is resolved |
| Fix | As quickly as severity requires; issues that could affect escrowed funds take priority over all other work |
| Disclosure | Agreed with you, normally within **90 days** of your report or once a fix is deployed, whichever comes first |

Fixes to the deployed program require an upgrade approved by the PCN Board of Governors (2 of 3 voting governors under the current configuration), so deployment timing also depends on that approval. We will keep you informed.

We will credit you publicly once the issue is resolved, unless you prefer to remain anonymous.

## Scope

**In scope**

- The program source in this repository (`programs/pcn-seed-escrow`)
- The deployed Devnet program `G739HKujVFdpaf4iU3LHzPwjZ7nN34uDKF6u3ZAMQ45i`, its Config account and privileged authorities
- The escrow's use of the Board's Squads v4 multisig: thresholds, member permissions, vault mapping and any alternative privileged path
- Discrepancies between this repository's documentation and on-chain state, or failures to reproduce the published build

**Out of scope**

- Vulnerabilities in third-party software, such as the Squads v4 program, the Solana runtime or validators, the SPL Token program or Anchor. Please report those to their maintainers, and tell us too if they affect this program.
- Puddingify's permissioned PCN (Hyperledger Fabric) network and private infrastructure, which are not publicly accessible. Issues in Puddingify's website and web services fall under the [organization-wide policy](https://puddingify.com/security-policy/).
- Denial-of-service, transaction spam or resource exhaustion on any network
- Social engineering or phishing of Puddingify staff, governors, verifiers or participants

## How to test

**Authorized**

- Reviewing, compiling and verifying the source as described in [VERIFICATION.md](docs/VERIFICATION.md)
- Deploying copies of the program, modified or unmodified, to a **local test validator** (for example `solana-test-validator`) or to a **Devnet program ID you control**, solely to test for and report vulnerabilities, as permitted by Section 1(d) of the [LICENSE](LICENSE)
- Read-only inspection of the live Devnet deployment: reading accounts and transactions, and simulating transactions without submitting them

**Not authorized**

- Submitting transactions intended to exploit, or test for exploits against, Puddingify's live Devnet deployment, its campaigns, member passes, Config or Squads multisig. Although Devnet assets have no monetary value, the deployment supports a live demonstration with real participants and governors.
- Any activity involving mainnet, real funds or other people's assets
- Attempting to obtain or compromise governor, executor, registrar or other Puddingify keys or infrastructure

If a finding can only be confirmed against the live deployment, report it and we will arrange a safe way to test it with you.

## Safe harbor

When you research and report a vulnerability in good faith and follow this policy, we consider your activities authorized, and:

- We will not pursue or support legal action against you, including under anti-hacking laws (such as the U.S. Computer Fraud and Abuse Act or Canada's Criminal Code) or anti-circumvention laws (such as the DMCA), for research carried out under this policy
- The activities listed under **Authorized** above are permitted under the [LICENSE](LICENSE), and we will not treat them as a breach of it
- If a third party takes legal action against you for research you did under this policy, we will make it known that your activities were authorized by us

Good faith means you followed this policy, avoided harm to participants and services, kept details confidential until the agreed disclosure date, and did not use a finding for personal gain beyond the research itself. This safe harbor does not cover actions that break the law in ways unrelated to the research, or systems Puddingify does not own or control.

If you are unsure whether something is authorized, ask at security@puddingify.com **before** doing it.

## Governance and identity considerations

Report discrepancies involving program fingerprints, privileged authorities, Squads thresholds or configuration permissions through the same private channels.

The current program is upgradeable and the Board controls privileged actions. Verification of one deployment or configuration does not establish the security of future versions.

The current demo has KYC enforcement disabled; that is a disclosed development configuration. Do not submit identity records as evidence or attempt to access private PCN ledger data.

## Bug bounty

Puddingify does not currently run a paid bug bounty, and this policy does not create a right to compensation. We are grateful for every good-faith report and will acknowledge your contribution.

## Contact

- Security reports: security@puddingify.com, or **Report a vulnerability** on this repository's Security tab
- Licensing questions: legal-admin@puddingify.com

[Return to README](README.md)
