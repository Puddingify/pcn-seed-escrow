# Third-Party Notices

This repository publishes Puddingify's proprietary Solana escrow implementation for review and verification. It is not a distribution of the entirety of Puddingify or the Puddingify Creators Network (PCN).

## Hyperledger Fabric

PCN uses Hyperledger Fabric, a permissioned blockchain framework made available under the Apache License, Version 2.0.

- [Hyperledger Fabric source](https://github.com/hyperledger/fabric)
- [Upstream LICENSE](https://github.com/hyperledger/fabric/blob/main/LICENSE)
- [Upstream NOTICE](https://github.com/hyperledger/fabric/blob/main/NOTICE)
- [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0)

Puddingify's use of Fabric does not change the license applicable to Fabric or other third-party code. Puddingify's independently developed proprietary code is separately licensed to the extent that Puddingify has the relevant rights.

Fabric is referenced here as underlying PCN infrastructure; its presence in the broader architecture does not mean Fabric source code is included in this Solana repository.

## Other technologies

The program and verification process reference Solana, Anchor, Squads v4, Solana Verify, Rust, Cargo and Docker. The broader platform also uses AWS infrastructure, WordPress web servers and Stripe identity verification services.

The Squads v4 multisig is a separately deployed program maintained by Squads and licensed primarily under AGPL-3.0 ([source](https://github.com/Squads-Protocol/v4)). This repository contains no Squads source code; the escrow program only checks that the Board's Squads vault address signed privileged instructions.

These references identify technologies and services, not a claim of affiliation or endorsement, or a complete inventory of software distributed in this repository. Each third-party component and service remains subject to its applicable license or terms.

## Repository dependencies and notices

Third-party source, libraries, dependencies and bundled artifacts remain subject to their respective licenses. The Puddingify [LICENSE](LICENSE) does not supersede rights independently granted by those licenses.

Consult the repository's Cargo manifests and lockfile, upstream component license texts, and attribution notices. When third-party code or compiled components are redistributed, retain all applicable copyright, license and NOTICE material and satisfy the corresponding redistribution obligations.

This document is a technology attribution and licensing-scope notice, not a complete dependency-level license audit. Any additional required license texts and notices must accompany the actual distributed components.

## Trademarks

Third-party names and marks belong to their respective owners. References are descriptive and do not imply sponsorship or endorsement.

[Return to README](README.md)
