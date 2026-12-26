//! PCN Seed Funder escrow — Solana program (Anchor).
//!
//! Non-custodial escrow for Puddingify Creators Network funding proposals.
//! Funds sit in a vault owned by a program PDA. Nobody (including Puddingify)
//! can send them anywhere except:
//!   * to the campaign creator's own token account (release), or
//!   * back to the original contributor's own token account (refund).
//!
//! Fabric is the system of record for proposals, Seed Funder attribution and
//! milestones. This program emits events that PCN verifier orgs watch and
//! attest into Fabric.
//!
//! Rules:
//!   * Registration is always required: every creator and contributor wallet
//!     must hold an active MemberPass, issued by the PCN registrar only after
//!     the wallet is bound to a registered Fabric identity (identity-verify).
//!   * KYC-ready: each pass carries `kyc_verified`. It is not checked while
//!     `kyc_required` is false (PoC/devnet). After the admin calls
//!     `enable_kyc` (one-way), only KYC-verified passes may create campaigns
//!     or contribute.
//!   * Accepted mints: USDC and USDT only (set in Config).
//!   * All-or-nothing: if the goal is not met by the deadline, every
//!     contributor can be refunded in full (permissionless crank).
//!   * Tranches: each campaign stores its release schedule (1-8 tranches, in
//!     basis points summing to 10 000). After the deadline, if the goal was
//!     met, the PCN release authority (a Squads multisig of PCN orgs, acting
//!     on Fabric milestone decisions) releases them strictly in order with
//!     `release_tranche(i)`. The program computes every amount: no signer can
//!     pay ahead of the schedule or choose an amount.
//!   * Cancel (creator or release authority) freezes the campaign; whatever
//!     remains in the vault is refunded pro-rata.
//!   * Network fee (`fee_bps`, hard-capped at MAX_FEE_BPS) is taken in full
//!     from the total raised at the FIRST tranche release, to the Puddingify
//!     treasury. Failed campaigns and refunds are never charged.

use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

declare_id!("G739HKujVFdpaf4iU3LHzPwjZ7nN34uDKF6u3ZAMQ45i"); // replace via `anchor keys sync`

/// 0.01 of a 6-decimal stablecoin.
pub const MIN_CONTRIBUTION: u64 = 10_000;
pub const STABLE_DECIMALS: u8 = 6;
/// Hard ceiling on the network fee, enforced in code: 5.00%.
/// Admin can tune `fee_bps` below this but can never exceed it.
pub const MAX_FEE_BPS: u16 = 500;
pub const MAX_TRANCHES: usize = 8;
/// `kind` 2: the creator's own funds. Counted toward the goal, never a Seed Funder.
pub const KIND_CREATOR: u8 = 2;
/// The creator may add own funds only in the last 1/5 (20%) of the campaign's time…
pub const CREATOR_WINDOW_DIVISOR: i64 = 5;
/// …and in total at most 1/10 (10%) of the goal.
pub const CREATOR_CAP_DIVISOR: u128 = 10;

#[program]
pub mod pcn_seed_escrow {
    use super::*;

    // ───────────────────────────── admin ─────────────────────────────

    /// One-time setup. Only the program's upgrade authority may call it,
    /// which prevents someone front-running initialization after deploy.
    pub fn init_config(
        ctx: Context<InitConfig>,
        release_authority: Pubkey,
        registrar: Pubkey,
        usdc_mint: Pubkey,
        usdt_mint: Pubkey,
        treasury: Pubkey,
        fee_bps: u16,
    ) -> Result<()> {
        require!(fee_bps <= MAX_FEE_BPS, EscrowError::FeeTooHigh);
        let c = &mut ctx.accounts.config;
        c.treasury = treasury;
        c.fee_bps = fee_bps;
        c.kyc_required = false; // PoC / devnet default; see enable_kyc
        c.admin = ctx.accounts.admin.key();
        c.release_authority = release_authority;
        c.registrar = registrar;
        c.usdc_mint = usdc_mint;
        c.usdt_mint = usdt_mint;
        c.bump = ctx.bumps.config;
        Ok(())
    }

    pub fn set_authorities(
        ctx: Context<AdminOnly>,
        release_authority: Pubkey,
        registrar: Pubkey,
    ) -> Result<()> {
        let c = &mut ctx.accounts.config;
        c.release_authority = release_authority;
        c.registrar = registrar;
        emit!(AuthoritiesChanged { release_authority, registrar });
        Ok(())
    }

    /// One-way latch: switches on mandatory MemberPass checks for creating
    /// campaigns and contributing. There is deliberately no instruction to
    /// switch it off again, so production members can rely on it.
    pub fn enable_kyc(ctx: Context<AdminOnly>) -> Result<()> {
        let c = &mut ctx.accounts.config;
        require!(!c.kyc_required, EscrowError::KycAlreadyEnabled);
        c.kyc_required = true;
        emit!(KycEnabled { timestamp: Clock::get()?.unix_timestamp });
        Ok(())
    }

    pub fn set_fee(ctx: Context<AdminOnly>, treasury: Pubkey, fee_bps: u16) -> Result<()> {
        require!(fee_bps <= MAX_FEE_BPS, EscrowError::FeeTooHigh);
        let c = &mut ctx.accounts.config;
        c.treasury = treasury;
        c.fee_bps = fee_bps;
        emit!(FeeChanged { treasury, fee_bps });
        Ok(())
    }

    /// Step 1 of handing the escrow to a new admin (for example a Squads vault).
    /// Nothing changes until the new admin accepts (step 2), so a wrong address
    /// can never lock the escrow: the current admin can cancel and propose again.
    pub fn propose_admin(ctx: Context<ProposeAdmin>, new_admin: Pubkey) -> Result<()> {
        require!(new_admin != Pubkey::default(), EscrowError::InvalidNewAdmin);
        require!(new_admin != ctx.accounts.config.admin, EscrowError::InvalidNewAdmin);
        let p = &mut ctx.accounts.pending_admin;
        p.new_admin = new_admin;
        p.proposed_by = ctx.accounts.admin.key();
        p.proposed_at = Clock::get()?.unix_timestamp;
        p.bump = ctx.bumps.pending_admin;
        emit!(AdminTransferProposed { current_admin: p.proposed_by, new_admin });
        Ok(())
    }

    /// The current admin withdraws a hand-over that has not been accepted.
    pub fn cancel_admin_transfer(ctx: Context<CancelAdminTransfer>) -> Result<()> {
        emit!(AdminTransferCancelled { new_admin: ctx.accounts.pending_admin.new_admin });
        Ok(())
    }

    /// Step 2: the proposed admin signs to accept. Only then does `config.admin` change.
    pub fn accept_admin(ctx: Context<AcceptAdmin>) -> Result<()> {
        let old_admin = ctx.accounts.config.admin;
        let new_admin = ctx.accounts.new_admin.key();
        ctx.accounts.config.admin = new_admin;
        emit!(AdminChanged { old_admin, new_admin });
        Ok(())
    }

    // ──────────────────────────── membership ────────────────────────────

    /// KYC authority issues a pass binding a Solana wallet to a PCN identity.
    /// `pcn_id_hash` = SHA-256 of the Fabric member ID (no PII on Solana).
    pub fn issue_member_pass(ctx: Context<IssueMemberPass>, pcn_id_hash: [u8; 32]) -> Result<()> {
        let p = &mut ctx.accounts.member_pass;
        p.wallet = ctx.accounts.wallet.key();
        p.pcn_id_hash = pcn_id_hash;
        p.active = true;
        p.kyc_verified = false;   // set separately once KYC exists (set_member_kyc)
        p.bump = ctx.bumps.member_pass;
        emit!(MemberPassChanged { wallet: p.wallet, pcn_id_hash, active: true });
        Ok(())
    }

    pub fn set_member_pass_active(ctx: Context<SetMemberPass>, active: bool) -> Result<()> {
        let p = &mut ctx.accounts.member_pass;
        p.active = active;
        emit!(MemberPassChanged { wallet: p.wallet, pcn_id_hash: p.pcn_id_hash, active });
        Ok(())
    }

    pub fn set_member_kyc(ctx: Context<SetMemberPass>, kyc_verified: bool) -> Result<()> {
        let p = &mut ctx.accounts.member_pass;
        p.kyc_verified = kyc_verified;
        emit!(MemberKycChanged { wallet: p.wallet, kyc_verified });
        Ok(())
    }

    // ───────────────────────────── campaign ─────────────────────────────

    /// `proposal_id` = SHA-256 of the Fabric proposal ID. The PDA is seeded
    /// with the creator's key too, so nobody can squat another creator's ID.
    pub fn initialize_campaign(
        ctx: Context<InitializeCampaign>,
        proposal_id: [u8; 32],
        goal: u64,
        deadline: i64,
        tranche_bps: Vec<u16>,
    ) -> Result<()> {
        require!(goal >= MIN_CONTRIBUTION, EscrowError::InvalidGoal);
        require!(!tranche_bps.is_empty() && tranche_bps.len() <= MAX_TRANCHES, EscrowError::InvalidTranches);
        require!(tranche_bps.iter().all(|b| *b > 0), EscrowError::InvalidTranches);
        require!(tranche_bps.iter().map(|b| *b as u32).sum::<u32>() == 10_000, EscrowError::InvalidTranches);
        require!(deadline > Clock::get()?.unix_timestamp, EscrowError::InvalidDeadline);
        check_member(&ctx.accounts.config, &ctx.accounts.creator_pass)?;

        let c = &mut ctx.accounts.campaign;
        c.proposal_id = proposal_id;
        c.creator = ctx.accounts.creator.key();
        c.mint = ctx.accounts.mint.key();
        c.goal = goal;
        c.deadline = deadline;
        c.total_raised = 0;
        c.total_released = 0;
        c.vault_at_cancel = 0;
        c.state = CampaignState::Open;
        c.bump = ctx.bumps.campaign;
        c.vault_bump = ctx.bumps.vault;
        c.tranche_bps = [0u16; MAX_TRANCHES];
        c.tranche_bps[..tranche_bps.len()].copy_from_slice(&tranche_bps);
        c.tranche_count = tranche_bps.len() as u8;
        c.tranches_released = 0;
        c.fee_paid = 0;
        c.opened_at = Clock::get()?.unix_timestamp;
        c.creator_funds = 0;
        c.fee_bps = ctx.accounts.config.fee_bps;

        emit!(CampaignCreated {
            campaign: c.key(),
            proposal_id,
            creator: c.creator,
            mint: c.mint,
            goal,
            deadline,
            tranche_bps,
        });
        Ok(())
    }

    /// `kind`: 0 = seed contribution, 1 = production-fee give-back,
    /// 2 = the creator's own funds (creator only, last 20% of the campaign, at most 10% of the goal).
    /// `rent_payer` may be the contributor or a Puddingify sponsor wallet;
    /// it gets the Contribution account rent back when the record is closed.
    pub fn contribute(ctx: Context<Contribute>, amount: u64, kind: u8) -> Result<()> {
        require!(amount >= MIN_CONTRIBUTION, EscrowError::BelowMinimum);
        require!(kind <= KIND_CREATOR, EscrowError::InvalidKind);
        let now = Clock::get()?.unix_timestamp;
        let campaign = &mut ctx.accounts.campaign;
        require!(campaign.state == CampaignState::Open, EscrowError::NotOpen);
        require!(now < campaign.deadline, EscrowError::DeadlinePassed);
        let pcn_id_hash = check_member(&ctx.accounts.config, &ctx.accounts.member_pass)?;
        if ctx.accounts.contributor.key() == campaign.creator {
            require!(kind == KIND_CREATOR, EscrowError::CreatorFundsOnly);
            let window_start = campaign.deadline - (campaign.deadline - campaign.opened_at) / CREATOR_WINDOW_DIVISOR;
            require!(now >= window_start, EscrowError::CreatorWindowNotOpen);
            let after = campaign.creator_funds.checked_add(amount).ok_or(EscrowError::Overflow)?;
            require!((after as u128) * CREATOR_CAP_DIVISOR <= campaign.goal as u128, EscrowError::CreatorCapExceeded);
            campaign.creator_funds = after;
        } else {
            require!(kind != KIND_CREATOR, EscrowError::NotTheCreator);
        }

        token_interface::transfer_checked(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                TransferChecked {
                    from: ctx.accounts.contributor_token_account.to_account_info(),
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                    authority: ctx.accounts.contributor.to_account_info(),
                },
            ),
            amount,
            ctx.accounts.mint.decimals,
        )?;

        let rec = &mut ctx.accounts.contribution;
        if rec.contributor == Pubkey::default() {
            rec.campaign = campaign.key();
            rec.contributor = ctx.accounts.contributor.key();
            rec.rent_payer = ctx.accounts.rent_payer.key();
            rec.amount = 0;
            rec.refunded = false;
            rec.bump = ctx.bumps.contribution;
        }
        rec.amount = rec.amount.checked_add(amount).ok_or(EscrowError::Overflow)?;
        campaign.total_raised = campaign
            .total_raised
            .checked_add(amount)
            .ok_or(EscrowError::Overflow)?;

        emit!(Contributed {
            campaign: campaign.key(),
            proposal_id: campaign.proposal_id,
            contributor: rec.contributor,
            pcn_id_hash,
            amount,
            kind,
            contributor_total: rec.amount,
            campaign_total: campaign.total_raised,
            timestamp: now,
        });
        Ok(())
    }

    /// Releases tranche `index` (strictly the next one) to the creator's own token
    /// account. Only after the deadline, only if the goal was met. The first
    /// release also pays the whole network fee on the total raised. Every
    /// amount is computed here; the last tranche takes what is left, so the
    /// vault always empties exactly.
    pub fn release_tranche(ctx: Context<Release>, index: u8) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let campaign = &ctx.accounts.campaign;
        require!(campaign.state == CampaignState::Open, EscrowError::NotOpen);
        require!(now >= campaign.deadline, EscrowError::FundingStillOpen);
        require!(campaign.total_raised >= campaign.goal, EscrowError::GoalNotMet);
        require!(index == campaign.tranches_released && index < campaign.tranche_count, EscrowError::WrongTranche);

        let (fee, tranche) = tranche_amounts(
            campaign.total_raised,
            campaign.fee_bps,
            &campaign.tranche_bps[..campaign.tranche_count as usize],
            index,
            campaign.fee_paid,
            ctx.accounts.vault.amount,
        )
        .ok_or(EscrowError::Overflow)?;
        let fee_total = if index == 0 { fee } else { campaign.fee_paid };

        let (creator, proposal_id, bump) = (campaign.creator, campaign.proposal_id, campaign.bump);
        let seeds: &[&[u8]] = &[b"campaign", creator.as_ref(), proposal_id.as_ref(), &[bump]];
        if fee > 0 {
            vault_transfer(
                &ctx.accounts.token_program,
                &ctx.accounts.vault,
                &ctx.accounts.mint,
                ctx.accounts.treasury_token_account.to_account_info(),
                ctx.accounts.campaign.to_account_info(),
                seeds,
                fee,
            )?;
        }
        if tranche > 0 {
            vault_transfer(
                &ctx.accounts.token_program,
                &ctx.accounts.vault,
                &ctx.accounts.mint,
                ctx.accounts.creator_token_account.to_account_info(),
                ctx.accounts.campaign.to_account_info(),
                seeds,
                tranche,
            )?;
        }

        let campaign = &mut ctx.accounts.campaign;
        let gross = fee.checked_add(tranche).ok_or(EscrowError::Overflow)?;
        campaign.total_released = campaign.total_released.checked_add(gross).ok_or(EscrowError::Overflow)?;
        campaign.fee_paid = fee_total;
        campaign.tranches_released = index + 1;
        emit!(Released {
            campaign: campaign.key(),
            proposal_id,
            tranche_index: index,
            amount: gross,
            net_to_creator: tranche,
            fee,
            total_released: campaign.total_released,
            timestamp: now,
        });
        Ok(())
    }

    /// Creator or release authority cancels. Not allowed once the campaign
    /// has already failed (deadline passed, goal unmet) — failed campaigns
    /// refund in full via `refund` without a cancel.
    pub fn cancel(ctx: Context<Cancel>) -> Result<()> {
        let signer = ctx.accounts.authority.key();
        let campaign = &mut ctx.accounts.campaign;
        require!(
            signer == campaign.creator || signer == ctx.accounts.config.release_authority,
            EscrowError::Unauthorized
        );
        require!(campaign.state == CampaignState::Open, EscrowError::NotOpen);
        require!(!campaign.has_failed(Clock::get()?.unix_timestamp), EscrowError::AlreadyFailed);
        require!(campaign.tranches_released < campaign.tranche_count, EscrowError::NothingLeft);

        campaign.state = CampaignState::Cancelled;
        campaign.vault_at_cancel = ctx.accounts.vault.amount;
        emit!(Cancelled {
            campaign: campaign.key(),
            proposal_id: campaign.proposal_id,
            by: signer,
            vault_at_cancel: campaign.vault_at_cancel,
        });
        Ok(())
    }

    /// Permissionless: anyone may crank, funds only go to the contributor.
    pub fn refund(ctx: Context<Refund>) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let campaign = &ctx.accounts.campaign;
        let rec = &ctx.accounts.contribution;
        require!(!rec.refunded, EscrowError::AlreadyRefunded);

        let amount = match campaign.state {
            CampaignState::Cancelled => {
                // pro-rata share of what was left at cancel time
                ((rec.amount as u128)
                    .checked_mul(campaign.vault_at_cancel as u128)
                    .ok_or(EscrowError::Overflow)?
                    / campaign.total_raised as u128) as u64
            }
            CampaignState::Open if campaign.has_failed(now) => rec.amount,
            _ => return err!(EscrowError::NotRefundable),
        };

        let (creator, proposal_id, bump) = (campaign.creator, campaign.proposal_id, campaign.bump);
        if amount > 0 {
            let seeds: &[&[u8]] = &[b"campaign", creator.as_ref(), proposal_id.as_ref(), &[bump]];
            vault_transfer(
                &ctx.accounts.token_program,
                &ctx.accounts.vault,
                &ctx.accounts.mint,
                ctx.accounts.contributor_token_account.to_account_info(),
                ctx.accounts.campaign.to_account_info(),
                seeds,
                amount,
            )?;
        }

        let rec = &mut ctx.accounts.contribution;
        rec.refunded = true;
        emit!(Refunded {
            campaign: ctx.accounts.campaign.key(),
            proposal_id,
            contributor: rec.contributor,
            amount,
            timestamp: now,
        });
        Ok(())
    }

    /// Reclaim rent once the record can no longer matter for a refund.
    /// Fabric keeps the permanent Seed Funder record; this account is only
    /// needed while money could still flow back.
    pub fn close_contribution(ctx: Context<CloseContribution>) -> Result<()> {
        let c = &ctx.accounts.campaign;
        let rec = &ctx.accounts.contribution;
        let fully_released = c.state == CampaignState::Open
            && c.tranche_count > 0
            && c.tranches_released == c.tranche_count;
        require!(rec.refunded || fully_released, EscrowError::StillRefundable);
        Ok(())
    }
}

// ───────────────────────────── helpers ─────────────────────────────

/// Registration is always enforced (the account's seeds constraint ties the
/// pass to the signing wallet); KYC only once `enable_kyc` has been called.
fn check_member(config: &Config, pass: &MemberPass) -> Result<[u8; 32]> {
    require!(pass.active, EscrowError::NotAMember);
    require!(!config.kyc_required || pass.kyc_verified, EscrowError::KycNotVerified);
    Ok(pass.pcn_id_hash)
}

fn vault_transfer<'info>(
    token_program: &Interface<'info, TokenInterface>,
    vault: &InterfaceAccount<'info, TokenAccount>,
    mint: &InterfaceAccount<'info, Mint>,
    to: AccountInfo<'info>,
    campaign: AccountInfo<'info>,
    seeds: &[&[u8]],
    amount: u64,
) -> Result<()> {
    let signer = &[seeds];
    token_interface::transfer_checked(
        CpiContext::new_with_signer(
            token_program.to_account_info(),
            TransferChecked {
                from: vault.to_account_info(),
                mint: mint.to_account_info(),
                to,
                authority: campaign,
            },
            signer,
        ),
        amount,
        mint.decimals,
    )
}

// ───────────────────────────── state ─────────────────────────────

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
    pub release_authority: Pubkey,
    pub registrar: Pubkey,
    pub usdc_mint: Pubkey,
    pub usdt_mint: Pubkey,
    pub treasury: Pubkey,
    pub fee_bps: u16,
    pub kyc_required: bool,
    pub bump: u8,
}

/// A hand-over of the admin role that is waiting for the new admin to accept.
/// A separate account, so the live `Config` keeps its size and layout.
#[account]
#[derive(InitSpace)]
pub struct PendingAdmin {
    pub new_admin: Pubkey,
    pub proposed_by: Pubkey,
    pub proposed_at: i64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct MemberPass {
    pub wallet: Pubkey,
    pub pcn_id_hash: [u8; 32],
    pub active: bool,
    pub kyc_verified: bool,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
pub enum CampaignState {
    Open,
    Cancelled,
}

#[account]
#[derive(InitSpace)]
pub struct Campaign {
    pub proposal_id: [u8; 32],
    pub creator: Pubkey,
    pub mint: Pubkey,
    pub goal: u64,
    pub deadline: i64,
    pub total_raised: u64,
    pub total_released: u64,
    pub vault_at_cancel: u64,
    pub state: CampaignState,
    pub bump: u8,
    pub vault_bump: u8,
    pub tranche_bps: [u16; MAX_TRANCHES],
    pub tranche_count: u8,
    pub tranches_released: u8,
    pub fee_paid: u64,
    /// When the campaign opened (unix seconds): the start of the creator-funds window is measured from it.
    pub opened_at: i64,
    /// The creator's own funds in this campaign (kind 2), capped at 10% of the goal.
    pub creator_funds: u64,
    /// The network fee in force when the campaign opened. A later set_fee never changes it.
    pub fee_bps: u16,
}

impl Campaign {
    pub fn has_failed(&self, now: i64) -> bool {
        now >= self.deadline && self.total_raised < self.goal
    }
}

#[account]
#[derive(InitSpace)]
pub struct Contribution {
    pub campaign: Pubkey,
    pub contributor: Pubkey,
    pub rent_payer: Pubkey,
    pub amount: u64,
    pub refunded: bool,
    pub bump: u8,
}

// ───────────────────────────── accounts ─────────────────────────────

#[derive(Accounts)]
pub struct InitConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(init, payer = admin, space = 8 + Config::INIT_SPACE, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    #[account(constraint = program.programdata_address()? == Some(program_data.key()))]
    pub program: Program<'info, crate::program::PcnSeedEscrow>,
    #[account(constraint = program_data.upgrade_authority_address == Some(admin.key()) @ EscrowError::Unauthorized)]
    pub program_data: Account<'info, ProgramData>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AdminOnly<'info> {
    pub admin: Signer<'info>,
    #[account(mut, seeds = [b"config"], bump = config.bump, has_one = admin @ EscrowError::Unauthorized)]
    pub config: Account<'info, Config>,
}

#[derive(Accounts)]
pub struct ProposeAdmin<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(seeds = [b"config"], bump = config.bump, has_one = admin @ EscrowError::Unauthorized)]
    pub config: Account<'info, Config>,
    /// One hand-over at a time: `init` fails while another is pending.
    #[account(init, payer = admin, space = 8 + PendingAdmin::INIT_SPACE, seeds = [b"pending_admin"], bump)]
    pub pending_admin: Account<'info, PendingAdmin>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CancelAdminTransfer<'info> {
    pub admin: Signer<'info>,
    #[account(seeds = [b"config"], bump = config.bump, has_one = admin @ EscrowError::Unauthorized)]
    pub config: Account<'info, Config>,
    /// CHECK: only receives the proposal's rent back; must be whoever paid it.
    #[account(mut, address = pending_admin.proposed_by @ EscrowError::Unauthorized)]
    pub proposed_by: UncheckedAccount<'info>,
    #[account(mut, seeds = [b"pending_admin"], bump = pending_admin.bump, close = proposed_by)]
    pub pending_admin: Account<'info, PendingAdmin>,
}

#[derive(Accounts)]
pub struct AcceptAdmin<'info> {
    /// The proposed admin. A Squads vault signs this through an approved proposal.
    pub new_admin: Signer<'info>,
    #[account(mut, seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, Config>,
    /// CHECK: only receives the proposal's rent back; must be whoever paid it.
    #[account(mut, address = pending_admin.proposed_by @ EscrowError::Unauthorized)]
    pub proposed_by: UncheckedAccount<'info>,
    #[account(mut, seeds = [b"pending_admin"], bump = pending_admin.bump,
              constraint = pending_admin.new_admin == new_admin.key() @ EscrowError::Unauthorized,
              close = proposed_by)]
    pub pending_admin: Account<'info, PendingAdmin>,
}

#[derive(Accounts)]
pub struct IssueMemberPass<'info> {
    #[account(mut)]
    pub registrar: Signer<'info>,
    #[account(seeds = [b"config"], bump = config.bump, has_one = registrar @ EscrowError::Unauthorized)]
    pub config: Account<'info, Config>,
    /// CHECK: any wallet; ownership is proven off-chain during KYC (signed message).
    pub wallet: UncheckedAccount<'info>,
    #[account(
        init,
        payer = registrar,
        space = 8 + MemberPass::INIT_SPACE,
        seeds = [b"member", wallet.key().as_ref()],
        bump
    )]
    pub member_pass: Account<'info, MemberPass>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetMemberPass<'info> {
    pub registrar: Signer<'info>,
    #[account(seeds = [b"config"], bump = config.bump, has_one = registrar @ EscrowError::Unauthorized)]
    pub config: Account<'info, Config>,
    #[account(mut, seeds = [b"member", member_pass.wallet.as_ref()], bump = member_pass.bump)]
    pub member_pass: Account<'info, MemberPass>,
}

#[derive(Accounts)]
#[instruction(proposal_id: [u8; 32])]
pub struct InitializeCampaign<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    #[account(seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(seeds = [b"member", creator.key().as_ref()], bump = creator_pass.bump)]
    pub creator_pass: Account<'info, MemberPass>,
    #[account(
        mint::token_program = token_program,
        constraint = (mint.key() == config.usdc_mint || mint.key() == config.usdt_mint)
            && mint.decimals == STABLE_DECIMALS @ EscrowError::UnsupportedMint
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = creator,
        space = 8 + Campaign::INIT_SPACE,
        seeds = [b"campaign", creator.key().as_ref(), proposal_id.as_ref()],
        bump
    )]
    pub campaign: Account<'info, Campaign>,
    #[account(
        init,
        payer = creator,
        seeds = [b"vault", campaign.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = campaign,
        token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Contribute<'info> {
    pub contributor: Signer<'info>,
    /// Pays Contribution account rent (contributor or a Puddingify sponsor).
    #[account(mut)]
    pub rent_payer: Signer<'info>,
    #[account(seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(seeds = [b"member", contributor.key().as_ref()], bump = member_pass.bump)]
    pub member_pass: Account<'info, MemberPass>,
    #[account(
        mut,
        seeds = [b"campaign", campaign.creator.as_ref(), campaign.proposal_id.as_ref()],
        bump = campaign.bump
    )]
    pub campaign: Account<'info, Campaign>,
    #[account(mut, seeds = [b"vault", campaign.key().as_ref()], bump = campaign.vault_bump)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    #[account(address = campaign.mint)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = contributor,
        token::token_program = token_program
    )]
    pub contributor_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init_if_needed,
        payer = rent_payer,
        space = 8 + Contribution::INIT_SPACE,
        seeds = [b"contribution", campaign.key().as_ref(), contributor.key().as_ref()],
        bump
    )]
    pub contribution: Account<'info, Contribution>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Release<'info> {
    pub release_authority: Signer<'info>,
    #[account(seeds = [b"config"], bump = config.bump, has_one = release_authority @ EscrowError::Unauthorized)]
    pub config: Account<'info, Config>,
    #[account(
        mut,
        seeds = [b"campaign", campaign.creator.as_ref(), campaign.proposal_id.as_ref()],
        bump = campaign.bump
    )]
    pub campaign: Account<'info, Campaign>,
    #[account(mut, seeds = [b"vault", campaign.key().as_ref()], bump = campaign.vault_bump)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    #[account(address = campaign.mint)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::token_program = token_program,
        constraint = creator_token_account.owner == campaign.creator @ EscrowError::WrongDestination
    )]
    pub creator_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = mint,
        token::token_program = token_program,
        constraint = treasury_token_account.owner == config.treasury @ EscrowError::WrongDestination
    )]
    pub treasury_token_account: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct Cancel<'info> {
    pub authority: Signer<'info>,
    #[account(seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(
        mut,
        seeds = [b"campaign", campaign.creator.as_ref(), campaign.proposal_id.as_ref()],
        bump = campaign.bump
    )]
    pub campaign: Account<'info, Campaign>,
    #[account(seeds = [b"vault", campaign.key().as_ref()], bump = campaign.vault_bump)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
}

#[derive(Accounts)]
pub struct Refund<'info> {
    #[account(
        seeds = [b"campaign", campaign.creator.as_ref(), campaign.proposal_id.as_ref()],
        bump = campaign.bump
    )]
    pub campaign: Account<'info, Campaign>,
    #[account(mut, seeds = [b"vault", campaign.key().as_ref()], bump = campaign.vault_bump)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    #[account(address = campaign.mint)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        seeds = [b"contribution", campaign.key().as_ref(), contribution.contributor.as_ref()],
        bump = contribution.bump,
        has_one = campaign
    )]
    pub contribution: Account<'info, Contribution>,
    #[account(
        mut,
        token::mint = mint,
        token::token_program = token_program,
        constraint = contributor_token_account.owner == contribution.contributor @ EscrowError::WrongDestination
    )]
    pub contributor_token_account: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct CloseContribution<'info> {
    #[account(
        seeds = [b"campaign", campaign.creator.as_ref(), campaign.proposal_id.as_ref()],
        bump = campaign.bump
    )]
    pub campaign: Account<'info, Campaign>,
    #[account(
        mut,
        seeds = [b"contribution", campaign.key().as_ref(), contribution.contributor.as_ref()],
        bump = contribution.bump,
        has_one = campaign,
        has_one = rent_payer,
        close = rent_payer
    )]
    pub contribution: Account<'info, Contribution>,
    #[account(mut)]
    pub rent_payer: SystemAccount<'info>,
}

// ───────────────────────────── events ─────────────────────────────

#[event]
pub struct AuthoritiesChanged {
    pub release_authority: Pubkey,
    pub registrar: Pubkey,
}

#[event]
pub struct AdminTransferProposed {
    pub current_admin: Pubkey,
    pub new_admin: Pubkey,
}

#[event]
pub struct AdminTransferCancelled {
    pub new_admin: Pubkey,
}

#[event]
pub struct AdminChanged {
    pub old_admin: Pubkey,
    pub new_admin: Pubkey,
}

#[event]
pub struct MemberKycChanged {
    pub wallet: Pubkey,
    pub kyc_verified: bool,
}

#[event]
pub struct KycEnabled {
    pub timestamp: i64,
}

#[event]
pub struct FeeChanged {
    pub treasury: Pubkey,
    pub fee_bps: u16,
}

#[event]
pub struct MemberPassChanged {
    pub wallet: Pubkey,
    pub pcn_id_hash: [u8; 32],
    pub active: bool,
}

#[event]
pub struct CampaignCreated {
    pub campaign: Pubkey,
    pub proposal_id: [u8; 32],
    pub creator: Pubkey,
    pub mint: Pubkey,
    pub goal: u64,
    pub deadline: i64,
    pub tranche_bps: Vec<u16>,
}

#[event]
pub struct Contributed {
    pub campaign: Pubkey,
    pub proposal_id: [u8; 32],
    pub contributor: Pubkey,
    pub pcn_id_hash: [u8; 32],
    pub amount: u64,
    pub kind: u8,
    pub contributor_total: u64,
    pub campaign_total: u64,
    pub timestamp: i64,
}

#[event]
pub struct Released {
    pub campaign: Pubkey,
    pub proposal_id: [u8; 32],
    pub tranche_index: u8,
    /// Gross amount drawn from the vault (= net_to_creator + fee).
    pub amount: u64,
    pub net_to_creator: u64,
    pub fee: u64,
    pub total_released: u64,
    pub timestamp: i64,
}

#[event]
pub struct Cancelled {
    pub campaign: Pubkey,
    pub proposal_id: [u8; 32],
    pub by: Pubkey,
    pub vault_at_cancel: u64,
}

#[event]
pub struct Refunded {
    pub campaign: Pubkey,
    pub proposal_id: [u8; 32],
    pub contributor: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

// ───────────────────────────── errors ─────────────────────────────

#[error_code]
pub enum EscrowError {
    #[msg("Signer is not authorized for this action")]
    Unauthorized,
    #[msg("Wallet has no active PCN member pass (not registered on PCN)")]
    NotAMember,
    #[msg("KYC is required and this member pass is not KYC-verified")]
    KycNotVerified,
    #[msg("Only the configured USDC/USDT mints (6 decimals) are accepted")]
    UnsupportedMint,
    #[msg("Goal must be at least the minimum contribution")]
    InvalidGoal,
    #[msg("Deadline must be in the future")]
    InvalidDeadline,
    #[msg("Contribution is below the 0.01 minimum")]
    BelowMinimum,
    #[msg("Unknown contribution kind")]
    InvalidKind,
    #[msg("Campaign is not open")]
    NotOpen,
    #[msg("Campaign deadline has passed")]
    DeadlinePassed,
    #[msg("Funding goal has not been met")]
    GoalNotMet,
    #[msg("Tranches must be 1-8 non-zero shares summing to 10000 basis points")]
    InvalidTranches,
    #[msg("Funding is still open until the deadline")]
    FundingStillOpen,
    #[msg("Only the next tranche can be released")]
    WrongTranche,
    #[msg("Every tranche has already been released")]
    NothingLeft,
    #[msg("Destination token account is not owned by the expected wallet")]
    WrongDestination,
    #[msg("Campaign already failed; use refund")]
    AlreadyFailed,
    #[msg("Contribution already refunded")]
    AlreadyRefunded,
    #[msg("Campaign is not in a refundable state")]
    NotRefundable,
    #[msg("Contribution may still be refundable")]
    StillRefundable,
    #[msg("KYC is already enabled")]
    KycAlreadyEnabled,
    #[msg("Fee exceeds the hard cap")]
    FeeTooHigh,
    #[msg("Arithmetic overflow")]
    Overflow,
    #[msg("The creator can only add their own funds (kind 2), never seed or production backing")]
    CreatorFundsOnly,
    #[msg("The creator can add own funds only in the last 20% of the campaign")]
    CreatorWindowNotOpen,
    #[msg("The creator's own funds can be at most 10% of the goal")]
    CreatorCapExceeded,
    #[msg("Only the creator can add creator funds")]
    NotTheCreator,
    #[msg("The new admin must be a different, non-empty address")]
    InvalidNewAdmin,
}

/// (fee, amount to the creator) for tranche `index`. The fee (on the whole
/// raise) is due only with tranche 0; every tranche is a share of what is left
/// after the fee; the last one takes whatever remains in the vault, so rounding
/// never strands funds.
pub fn tranche_amounts(
    total_raised: u64,
    fee_bps: u16,
    bps: &[u16],
    index: u8,
    fee_paid: u64,
    vault_amount: u64,
) -> Option<(u64, u64)> {
    let i = index as usize;
    if i >= bps.len() {
        return None;
    }
    let fee = if i == 0 { ((total_raised as u128) * (fee_bps as u128) / 10_000) as u64 } else { 0 };
    let fee_total = if i == 0 { fee } else { fee_paid };
    let pool = total_raised.checked_sub(fee_total)?;
    let tranche = if i + 1 == bps.len() {
        vault_amount.checked_sub(fee)?
    } else {
        ((pool as u128) * (bps[i] as u128) / 10_000) as u64
    };
    Some((fee, tranche))
}

#[cfg(test)]
mod tests {
    use super::tranche_amounts;

    /// Runs a whole schedule against a simulated vault; returns (fee, payouts).
    fn run(total: u64, fee_bps: u16, bps: &[u16]) -> (u64, Vec<u64>) {
        let mut vault = total;
        let mut fee_paid = 0;
        let mut out = vec![];
        for i in 0..bps.len() as u8 {
            let (fee, t) = tranche_amounts(total, fee_bps, bps, i, fee_paid, vault).unwrap();
            if i == 0 { fee_paid = fee; }
            vault -= fee + t;
            out.push(t);
        }
        assert_eq!(vault, 0, "vault must end empty");
        (fee_paid, out)
    }

    #[test]
    fn blueprint_25_40_25_10_at_1_5_percent() {
        let (fee, t) = run(1_000_000_000, 150, &[2500, 4000, 2500, 1000]);   // $1,000.00
        assert_eq!(fee, 15_000_000);                                       // $15.00, once
        assert_eq!(t, vec![246_250_000, 394_000_000, 246_250_000, 98_500_000]);
    }

    #[test]
    fn rounding_dust_goes_to_the_last_tranche() {
        let (fee, t) = run(1_000_001, 150, &[3333, 3333, 3334]);
        assert_eq!(fee + t.iter().sum::<u64>(), 1_000_001);
        assert!(t[2] >= t[0]);
    }

    #[test]
    fn single_tranche_and_minimum_amounts() {
        assert_eq!(run(10_000, 150, &[10_000]), (150, vec![9_850]));       // $0.01 raise
        assert_eq!(run(1, 150, &[10_000]), (0, vec![1]));
    }

    #[test]
    fn no_fee_after_the_first_tranche_and_out_of_range() {
        assert_eq!(tranche_amounts(100, 150, &[5000, 5000], 1, 1, 50).unwrap().0, 0);
        assert!(tranche_amounts(100, 150, &[10_000], 1, 0, 100).is_none());
    }
}
