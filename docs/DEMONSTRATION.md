# Puddingify — Live Technical Demonstration

## About this demonstration

Puddingify provides a range of tools and services across the entertainment industry. This demonstration includes socialCAPITAL, its tool for PCN members to pitch creative projects, support them with community funding and participate on a reputation-based basis.

The demonstration uses a functioning development-stage PCN network and a Solana Devnet escrow deployment. It is not a production launch, an investment solicitation or an invitation to transfer real funds. No financial investment return is offered by the demonstrated model.

## What is running

| Component | Demonstration configuration |
| --- | --- |
| Permissioned blockchain | Puddingify Creators Network (PCN), Hyperledger Fabric |
| PCN nodes | Four, on separate AWS servers |
| Application hosting | Separately hosted AWS web/application infrastructure |
| Public blockchain | Solana Devnet |
| Escrow program | PCN Seed Escrow, used exclusively by socialCAPITAL |
| Privileged governance | PCN Board of Governors, Squads v4, 2-of-3; the Board's vault is the escrow's upgrade authority, admin and release authority |
| Identity | Existing PCN blockchain identities for individuals and corporations |
| Identity verification | Stripe KYC required in normal operation; KYC enforcement disabled for the demo |
| Funds | Devnet test assets, not real monetary transfers |

The anticipated expansion to approximately 100 PCN nodes and a 5-of-12 or larger governance configuration is a development objective, not part of today's demonstrated configuration.

## Follow along independently

The following public evidence is available without access to the private PCN infrastructure:

- [Source repository](https://github.com/Puddingify/pcn-seed-escrow)
- [Escrow program on Solana Explorer (Devnet)](https://explorer.solana.com/address/G739HKujVFdpaf4iU3LHzPwjZ7nN34uDKF6u3ZAMQ45i?cluster=devnet)
- [The Board's vault (upgrade authority, escrow admin and release authority) on Solana Explorer](https://explorer.solana.com/address/Ajy1Eeqa5ba73HG25e1SGhwxozJMtJaCipoQM6ka21mA?cluster=devnet)
- [The Board's Squads multisig on Solana Explorer](https://explorer.solana.com/address/CpKxNLeiTBqTtjcwKc8YFt9MokBvj59imBjZNJGGafjQ?cluster=devnet)
- The Board's decision to take over payouts, 19 December 2026: [proposal](https://explorer.solana.com/tx/2cst2AfDZnCvZ2LY1pAPwRQKC33vmuonTUQ5dePLH7TN6aL3j7HsePnZ7nbxaCLwrJcRdHA9BoyZftSgBZx1UpbV?cluster=devnet) and [execution](https://explorer.solana.com/tx/7JfsssFqVgN5hJV5hgueq8VCTi5nN8bpknC6t18qnbK4NK4FdhdBBAKdNC84jcTLfhX82x1yUQ14GhkVLTnmumB?cluster=devnet)
- [Reproducible build and governance verification instructions](VERIFICATION.md)

Expected program fingerprint:

```text
e8ebdedc15292141d6db69ccaeca814d3292d3e5be77929f617567b431962b1d
```

Retrieve the program's live fingerprint and compare it to the published value. Then rebuild the published source and compare the executable fingerprint as described in [VERIFICATION.md](VERIFICATION.md).

## Live transaction evidence

For transactions shown during the event, use the transaction signature displayed during the demonstration to independently inspect what happened on Devnet.

Open [Solana Explorer (Devnet)](https://explorer.solana.com/?cluster=devnet), search for the transaction signature and inspect the transaction's status, program instructions, accounts and token balance changes.

Relevant evidence may include campaign creation, funding contributions, governor approvals, executed tranche releases, cancellation and eligible refunds, as applicable to the demonstrated scenarios. A governance proposal or approval is not the same as an executed payout; inspect both where available.

Transaction signatures are not listed in advance of the demonstration.

## Scope of independent verification

| Publicly inspectable | Requires separate authorized evidence |
| --- | --- |
| Published escrow source and deployed bytecode | PCN's internal ledger and Fabric topology |
| Devnet transactions and token movements | PCN identity and participant verification logic |
| Upgrade authority and escrow configuration | Verifier selection and milestone evidence |
| Accessible Squads multisig configuration | Governors' real-world independence and key custody |

Please do not send real assets to the demonstration or disclose private keys, personal identity records or non-public infrastructure details.

Verification demonstrates specific technical properties of the public component; it is not a security audit or certification of the entire Puddingify ecosystem.

## Further reading

[README](../README.md) · [Architecture](ARCHITECTURE.md) · [Governance](GOVERNANCE.md) · [Verification](VERIFICATION.md) · [Security](../SECURITY.md) · [License](../LICENSE)
