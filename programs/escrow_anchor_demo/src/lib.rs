use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    self, CloseAccount, Mint, TokenAccount, TokenInterface, TransferChecked,
};

declare_id!("3TK4YnkqFZRdfKTcwRaU5puryDrhxR9EhXwiN6SfnJLm");

#[program]
pub mod escrow_anchor_demo {
    use super::*;

    pub fn initialize_escrow(
        ctx: Context<InitializeEscrow>,
        escrow_id: u64,
        maker_amount: u64,
        taker_amount: u64,
    ) -> Result<()> {
        require!(maker_amount > 0, EscrowError::AmountMustBePositive);
        require!(taker_amount > 0, EscrowError::AmountMustBePositive);
        require!(
            ctx.accounts.mint_a.key() != ctx.accounts.mint_b.key(),
            EscrowError::MintsMustDiffer
        );

        let escrow = &mut ctx.accounts.escrow;
        escrow.escrow_id = escrow_id;
        escrow.maker = ctx.accounts.maker.key();
        escrow.taker = ctx.accounts.taker.key();
        escrow.mint_a = ctx.accounts.mint_a.key();
        escrow.mint_b = ctx.accounts.mint_b.key();
        escrow.maker_amount = maker_amount;
        escrow.taker_amount = taker_amount;
        escrow.maker_deposited = false;
        escrow.taker_deposited = false;
        escrow.maker_confirmed = false;
        escrow.taker_confirmed = false;
        escrow.settled = false;
        escrow.cancelled = false;
        escrow.escrow_bump = ctx.bumps.escrow;
        escrow.vault_authority_bump = ctx.bumps.vault_authority;
        escrow.vault_a_bump = ctx.bumps.vault_a;
        escrow.vault_b_bump = ctx.bumps.vault_b;

        Ok(())
    }

    pub fn deposit_maker(ctx: Context<DepositMaker>) -> Result<()> {
        ctx.accounts.escrow.assert_active()?;
        require!(
            !ctx.accounts.escrow.maker_deposited,
            EscrowError::MakerAlreadyDeposited
        );

        transfer_tokens(
            &ctx.accounts.token_program,
            ctx.accounts.maker_token_a.to_account_info(),
            ctx.accounts.mint_a.to_account_info(),
            ctx.accounts.vault_a.to_account_info(),
            ctx.accounts.maker.to_account_info(),
            ctx.accounts.escrow.maker_amount,
            ctx.accounts.mint_a.decimals,
        )?;

        ctx.accounts.escrow.maker_deposited = true;
        Ok(())
    }

    pub fn deposit_taker(ctx: Context<DepositTaker>) -> Result<()> {
        ctx.accounts.escrow.assert_active()?;
        require!(
            !ctx.accounts.escrow.taker_deposited,
            EscrowError::TakerAlreadyDeposited
        );

        transfer_tokens(
            &ctx.accounts.token_program,
            ctx.accounts.taker_token_b.to_account_info(),
            ctx.accounts.mint_b.to_account_info(),
            ctx.accounts.vault_b.to_account_info(),
            ctx.accounts.taker.to_account_info(),
            ctx.accounts.escrow.taker_amount,
            ctx.accounts.mint_b.decimals,
        )?;

        ctx.accounts.escrow.taker_deposited = true;
        Ok(())
    }

    pub fn confirm_maker(ctx: Context<ConfirmMaker>) -> Result<()> {
        ctx.accounts.escrow.assert_active()?;
        require!(
            ctx.accounts.escrow.maker_deposited,
            EscrowError::MakerDepositMissing
        );
        require!(
            !ctx.accounts.escrow.maker_confirmed,
            EscrowError::MakerAlreadyConfirmed
        );

        ctx.accounts.escrow.maker_confirmed = true;
        Ok(())
    }

    pub fn confirm_taker(ctx: Context<ConfirmTaker>) -> Result<()> {
        ctx.accounts.escrow.assert_active()?;
        require!(
            ctx.accounts.escrow.taker_deposited,
            EscrowError::TakerDepositMissing
        );
        require!(
            !ctx.accounts.escrow.taker_confirmed,
            EscrowError::TakerAlreadyConfirmed
        );

        ctx.accounts.escrow.taker_confirmed = true;
        Ok(())
    }

    pub fn settle(ctx: Context<Settle>) -> Result<()> {
        ctx.accounts.escrow.assert_active()?;
        require!(
            ctx.accounts.escrow.is_ready_to_settle(),
            EscrowError::EscrowNotReadyToSettle
        );
        require_eq!(
            ctx.accounts.vault_a.amount,
            ctx.accounts.escrow.maker_amount,
            EscrowError::UnexpectedVaultABalance
        );
        require_eq!(
            ctx.accounts.vault_b.amount,
            ctx.accounts.escrow.taker_amount,
            EscrowError::UnexpectedVaultBBalance
        );

        let escrow_key = ctx.accounts.escrow.key();
        let bump_seed = [ctx.accounts.escrow.vault_authority_bump];
        let signer_seeds: &[&[&[u8]]] = &[&[
            Escrow::VAULT_AUTHORITY_SEED,
            escrow_key.as_ref(),
            &bump_seed,
        ]];

        transfer_tokens_signed(
            &ctx.accounts.token_program,
            ctx.accounts.vault_a.to_account_info(),
            ctx.accounts.mint_a.to_account_info(),
            ctx.accounts.taker_receive_a.to_account_info(),
            ctx.accounts.vault_authority.to_account_info(),
            signer_seeds,
            ctx.accounts.escrow.maker_amount,
            ctx.accounts.mint_a.decimals,
        )?;

        transfer_tokens_signed(
            &ctx.accounts.token_program,
            ctx.accounts.vault_b.to_account_info(),
            ctx.accounts.mint_b.to_account_info(),
            ctx.accounts.maker_receive_b.to_account_info(),
            ctx.accounts.vault_authority.to_account_info(),
            signer_seeds,
            ctx.accounts.escrow.taker_amount,
            ctx.accounts.mint_b.decimals,
        )?;

        close_token_account_signed(
            &ctx.accounts.token_program,
            ctx.accounts.vault_a.to_account_info(),
            ctx.accounts.maker.to_account_info(),
            ctx.accounts.vault_authority.to_account_info(),
            signer_seeds,
        )?;

        close_token_account_signed(
            &ctx.accounts.token_program,
            ctx.accounts.vault_b.to_account_info(),
            ctx.accounts.maker.to_account_info(),
            ctx.accounts.vault_authority.to_account_info(),
            signer_seeds,
        )?;

        ctx.accounts.escrow.settled = true;
        Ok(())
    }

    pub fn cancel(ctx: Context<CancelEscrow>) -> Result<()> {
        ctx.accounts.escrow.assert_active()?;
        require!(
            !(ctx.accounts.escrow.maker_confirmed && ctx.accounts.escrow.taker_confirmed),
            EscrowError::CannotCancelFullyConfirmedEscrow
        );

        let escrow_key = ctx.accounts.escrow.key();
        let bump_seed = [ctx.accounts.escrow.vault_authority_bump];
        let signer_seeds: &[&[&[u8]]] = &[&[
            Escrow::VAULT_AUTHORITY_SEED,
            escrow_key.as_ref(),
            &bump_seed,
        ]];

        if ctx.accounts.escrow.maker_deposited {
            transfer_tokens_signed(
                &ctx.accounts.token_program,
                ctx.accounts.vault_a.to_account_info(),
                ctx.accounts.mint_a.to_account_info(),
                ctx.accounts.maker_refund_a.to_account_info(),
                ctx.accounts.vault_authority.to_account_info(),
                signer_seeds,
                ctx.accounts.escrow.maker_amount,
                ctx.accounts.mint_a.decimals,
            )?;
        }

        if ctx.accounts.escrow.taker_deposited {
            transfer_tokens_signed(
                &ctx.accounts.token_program,
                ctx.accounts.vault_b.to_account_info(),
                ctx.accounts.mint_b.to_account_info(),
                ctx.accounts.taker_refund_b.to_account_info(),
                ctx.accounts.vault_authority.to_account_info(),
                signer_seeds,
                ctx.accounts.escrow.taker_amount,
                ctx.accounts.mint_b.decimals,
            )?;
        }

        close_token_account_signed(
            &ctx.accounts.token_program,
            ctx.accounts.vault_a.to_account_info(),
            ctx.accounts.maker.to_account_info(),
            ctx.accounts.vault_authority.to_account_info(),
            signer_seeds,
        )?;

        close_token_account_signed(
            &ctx.accounts.token_program,
            ctx.accounts.vault_b.to_account_info(),
            ctx.accounts.maker.to_account_info(),
            ctx.accounts.vault_authority.to_account_info(),
            signer_seeds,
        )?;

        ctx.accounts.escrow.cancelled = true;
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(escrow_id: u64)]
pub struct InitializeEscrow<'info> {
    #[account(mut)]
    pub maker: Signer<'info>,
    #[account(
        constraint = taker.key() != maker.key() @ EscrowError::MakerAndTakerMustDiffer
    )]
    /// CHECK: The maker chooses the expected taker public key up front.
    pub taker: UncheckedAccount<'info>,
    #[account(mint::token_program = token_program)]
    pub mint_a: InterfaceAccount<'info, Mint>,
    #[account(mint::token_program = token_program)]
    pub mint_b: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = maker,
        space = 8 + Escrow::INIT_SPACE,
        seeds = [Escrow::ESCROW_SEED, maker.key().as_ref(), escrow_id.to_le_bytes().as_ref()],
        bump
    )]
    pub escrow: Account<'info, Escrow>,
    #[account(
        seeds = [Escrow::VAULT_AUTHORITY_SEED, escrow.key().as_ref()],
        bump
    )]
    /// CHECK: PDA used only as the vault authority signer.
    pub vault_authority: UncheckedAccount<'info>,
    #[account(
        init,
        payer = maker,
        seeds = [Escrow::VAULT_A_SEED, escrow.key().as_ref()],
        bump,
        token::mint = mint_a,
        token::authority = vault_authority,
        token::token_program = token_program
    )]
    pub vault_a: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init,
        payer = maker,
        seeds = [Escrow::VAULT_B_SEED, escrow.key().as_ref()],
        bump,
        token::mint = mint_b,
        token::authority = vault_authority,
        token::token_program = token_program
    )]
    pub vault_b: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct DepositMaker<'info> {
    #[account(mut, address = escrow.maker)]
    pub maker: Signer<'info>,
    #[account(
        mut,
        seeds = [
            Escrow::ESCROW_SEED,
            escrow.maker.as_ref(),
            escrow.escrow_id.to_le_bytes().as_ref()
        ],
        bump = escrow.escrow_bump
    )]
    pub escrow: Account<'info, Escrow>,
    #[account(address = escrow.mint_a, mint::token_program = token_program)]
    pub mint_a: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        associated_token::mint = mint_a,
        associated_token::authority = maker,
        associated_token::token_program = token_program
    )]
    pub maker_token_a: InterfaceAccount<'info, TokenAccount>,
    #[account(
        seeds = [Escrow::VAULT_AUTHORITY_SEED, escrow.key().as_ref()],
        bump = escrow.vault_authority_bump
    )]
    /// CHECK: PDA used only for token account ownership checks.
    pub vault_authority: UncheckedAccount<'info>,
    #[account(
        mut,
        seeds = [Escrow::VAULT_A_SEED, escrow.key().as_ref()],
        bump = escrow.vault_a_bump,
        token::mint = mint_a,
        token::authority = vault_authority,
        token::token_program = token_program
    )]
    pub vault_a: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct DepositTaker<'info> {
    #[account(mut, address = escrow.taker)]
    pub taker: Signer<'info>,
    #[account(
        mut,
        seeds = [
            Escrow::ESCROW_SEED,
            escrow.maker.as_ref(),
            escrow.escrow_id.to_le_bytes().as_ref()
        ],
        bump = escrow.escrow_bump
    )]
    pub escrow: Account<'info, Escrow>,
    #[account(address = escrow.mint_b, mint::token_program = token_program)]
    pub mint_b: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        associated_token::mint = mint_b,
        associated_token::authority = taker,
        associated_token::token_program = token_program
    )]
    pub taker_token_b: InterfaceAccount<'info, TokenAccount>,
    #[account(
        seeds = [Escrow::VAULT_AUTHORITY_SEED, escrow.key().as_ref()],
        bump = escrow.vault_authority_bump
    )]
    /// CHECK: PDA used only for token account ownership checks.
    pub vault_authority: UncheckedAccount<'info>,
    #[account(
        mut,
        seeds = [Escrow::VAULT_B_SEED, escrow.key().as_ref()],
        bump = escrow.vault_b_bump,
        token::mint = mint_b,
        token::authority = vault_authority,
        token::token_program = token_program
    )]
    pub vault_b: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct ConfirmMaker<'info> {
    #[account(address = escrow.maker)]
    pub maker: Signer<'info>,
    #[account(
        mut,
        seeds = [
            Escrow::ESCROW_SEED,
            escrow.maker.as_ref(),
            escrow.escrow_id.to_le_bytes().as_ref()
        ],
        bump = escrow.escrow_bump
    )]
    pub escrow: Account<'info, Escrow>,
}

#[derive(Accounts)]
pub struct ConfirmTaker<'info> {
    #[account(address = escrow.taker)]
    pub taker: Signer<'info>,
    #[account(
        mut,
        seeds = [
            Escrow::ESCROW_SEED,
            escrow.maker.as_ref(),
            escrow.escrow_id.to_le_bytes().as_ref()
        ],
        bump = escrow.escrow_bump
    )]
    pub escrow: Account<'info, Escrow>,
}

#[derive(Accounts)]
pub struct Settle<'info> {
    #[account(
        mut,
        seeds = [
            Escrow::ESCROW_SEED,
            escrow.maker.as_ref(),
            escrow.escrow_id.to_le_bytes().as_ref()
        ],
        bump = escrow.escrow_bump
    )]
    pub escrow: Box<Account<'info, Escrow>>,
    #[account(mut, address = escrow.maker)]
    /// CHECK: Address checked against the escrow state.
    pub maker: UncheckedAccount<'info>,
    #[account(mut, address = escrow.taker)]
    /// CHECK: Address checked against the escrow state.
    pub taker: UncheckedAccount<'info>,
    #[account(address = escrow.mint_a, mint::token_program = token_program)]
    pub mint_a: Box<InterfaceAccount<'info, Mint>>,
    #[account(address = escrow.mint_b, mint::token_program = token_program)]
    pub mint_b: Box<InterfaceAccount<'info, Mint>>,
    #[account(
        mut,
        associated_token::mint = mint_b,
        associated_token::authority = maker,
        associated_token::token_program = token_program
    )]
    pub maker_receive_b: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(
        mut,
        associated_token::mint = mint_a,
        associated_token::authority = taker,
        associated_token::token_program = token_program
    )]
    pub taker_receive_a: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(
        seeds = [Escrow::VAULT_AUTHORITY_SEED, escrow.key().as_ref()],
        bump = escrow.vault_authority_bump
    )]
    /// CHECK: PDA signs transfers out of the vaults.
    pub vault_authority: UncheckedAccount<'info>,
    #[account(
        mut,
        seeds = [Escrow::VAULT_A_SEED, escrow.key().as_ref()],
        bump = escrow.vault_a_bump,
        token::mint = mint_a,
        token::authority = vault_authority,
        token::token_program = token_program
    )]
    pub vault_a: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(
        mut,
        seeds = [Escrow::VAULT_B_SEED, escrow.key().as_ref()],
        bump = escrow.vault_b_bump,
        token::mint = mint_b,
        token::authority = vault_authority,
        token::token_program = token_program
    )]
    pub vault_b: Box<InterfaceAccount<'info, TokenAccount>>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct CancelEscrow<'info> {
    #[account(
        constraint = authority.key() == escrow.maker || authority.key() == escrow.taker
            @ EscrowError::UnauthorizedCancel
    )]
    pub authority: Signer<'info>,
    #[account(
        mut,
        seeds = [
            Escrow::ESCROW_SEED,
            escrow.maker.as_ref(),
            escrow.escrow_id.to_le_bytes().as_ref()
        ],
        bump = escrow.escrow_bump
    )]
    pub escrow: Box<Account<'info, Escrow>>,
    #[account(mut, address = escrow.maker)]
    /// CHECK: Address checked against the escrow state.
    pub maker: UncheckedAccount<'info>,
    #[account(address = escrow.taker)]
    /// CHECK: Address checked against the escrow state.
    pub taker: UncheckedAccount<'info>,
    #[account(address = escrow.mint_a, mint::token_program = token_program)]
    pub mint_a: Box<InterfaceAccount<'info, Mint>>,
    #[account(address = escrow.mint_b, mint::token_program = token_program)]
    pub mint_b: Box<InterfaceAccount<'info, Mint>>,
    #[account(
        mut,
        associated_token::mint = mint_a,
        associated_token::authority = maker,
        associated_token::token_program = token_program
    )]
    pub maker_refund_a: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(
        mut,
        associated_token::mint = mint_b,
        associated_token::authority = taker,
        associated_token::token_program = token_program
    )]
    pub taker_refund_b: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(
        seeds = [Escrow::VAULT_AUTHORITY_SEED, escrow.key().as_ref()],
        bump = escrow.vault_authority_bump
    )]
    /// CHECK: PDA signs transfers out of the vaults.
    pub vault_authority: UncheckedAccount<'info>,
    #[account(
        mut,
        seeds = [Escrow::VAULT_A_SEED, escrow.key().as_ref()],
        bump = escrow.vault_a_bump,
        token::mint = mint_a,
        token::authority = vault_authority,
        token::token_program = token_program
    )]
    pub vault_a: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(
        mut,
        seeds = [Escrow::VAULT_B_SEED, escrow.key().as_ref()],
        bump = escrow.vault_b_bump,
        token::mint = mint_b,
        token::authority = vault_authority,
        token::token_program = token_program
    )]
    pub vault_b: Box<InterfaceAccount<'info, TokenAccount>>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[account]
#[derive(InitSpace)]
pub struct Escrow {
    pub escrow_id: u64,
    pub maker: Pubkey,
    pub taker: Pubkey,
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    pub maker_amount: u64,
    pub taker_amount: u64,
    pub maker_deposited: bool,
    pub taker_deposited: bool,
    pub maker_confirmed: bool,
    pub taker_confirmed: bool,
    pub settled: bool,
    pub cancelled: bool,
    pub escrow_bump: u8,
    pub vault_authority_bump: u8,
    pub vault_a_bump: u8,
    pub vault_b_bump: u8,
}

impl Escrow {
    pub const ESCROW_SEED: &'static [u8] = b"escrow";
    pub const VAULT_AUTHORITY_SEED: &'static [u8] = b"vault_authority";
    pub const VAULT_A_SEED: &'static [u8] = b"vault_a";
    pub const VAULT_B_SEED: &'static [u8] = b"vault_b";

    pub fn assert_active(&self) -> Result<()> {
        require!(!self.settled, EscrowError::EscrowAlreadySettled);
        require!(!self.cancelled, EscrowError::EscrowAlreadyCancelled);
        Ok(())
    }

    pub fn is_ready_to_settle(&self) -> bool {
        self.maker_deposited
            && self.taker_deposited
            && self.maker_confirmed
            && self.taker_confirmed
            && !self.settled
            && !self.cancelled
    }
}

#[error_code]
pub enum EscrowError {
    #[msg("Maker and taker must be different accounts.")]
    MakerAndTakerMustDiffer,
    #[msg("Escrow amounts must be greater than zero.")]
    AmountMustBePositive,
    #[msg("Token A and token B must use different mints.")]
    MintsMustDiffer,
    #[msg("The maker has already deposited token A.")]
    MakerAlreadyDeposited,
    #[msg("The taker has already deposited token B.")]
    TakerAlreadyDeposited,
    #[msg("Maker deposit is missing.")]
    MakerDepositMissing,
    #[msg("Taker deposit is missing.")]
    TakerDepositMissing,
    #[msg("The maker has already confirmed this escrow.")]
    MakerAlreadyConfirmed,
    #[msg("The taker has already confirmed this escrow.")]
    TakerAlreadyConfirmed,
    #[msg("Escrow is not ready to settle yet.")]
    EscrowNotReadyToSettle,
    #[msg("Escrow has already been settled.")]
    EscrowAlreadySettled,
    #[msg("Escrow has already been cancelled.")]
    EscrowAlreadyCancelled,
    #[msg("Only the maker or taker can cancel this escrow.")]
    UnauthorizedCancel,
    #[msg("A fully confirmed escrow cannot be cancelled.")]
    CannotCancelFullyConfirmedEscrow,
    #[msg("Vault A balance does not match the maker deposit amount.")]
    UnexpectedVaultABalance,
    #[msg("Vault B balance does not match the taker deposit amount.")]
    UnexpectedVaultBBalance,
}

fn transfer_tokens<'info>(
    token_program: &Interface<'info, TokenInterface>,
    from: AccountInfo<'info>,
    mint: AccountInfo<'info>,
    to: AccountInfo<'info>,
    authority: AccountInfo<'info>,
    amount: u64,
    decimals: u8,
) -> Result<()> {
    let accounts = TransferChecked {
        from,
        mint,
        to,
        authority,
    };
    let cpi_ctx = CpiContext::new(token_program.to_account_info(), accounts);
    token_interface::transfer_checked(cpi_ctx, amount, decimals)
}

fn transfer_tokens_signed<'info>(
    token_program: &Interface<'info, TokenInterface>,
    from: AccountInfo<'info>,
    mint: AccountInfo<'info>,
    to: AccountInfo<'info>,
    authority: AccountInfo<'info>,
    signer_seeds: &[&[&[u8]]],
    amount: u64,
    decimals: u8,
) -> Result<()> {
    let accounts = TransferChecked {
        from,
        mint,
        to,
        authority,
    };
    let cpi_ctx =
        CpiContext::new_with_signer(token_program.to_account_info(), accounts, signer_seeds);
    token_interface::transfer_checked(cpi_ctx, amount, decimals)
}

fn close_token_account_signed<'info>(
    token_program: &Interface<'info, TokenInterface>,
    account: AccountInfo<'info>,
    destination: AccountInfo<'info>,
    authority: AccountInfo<'info>,
    signer_seeds: &[&[&[u8]]],
) -> Result<()> {
    let accounts = CloseAccount {
        account,
        destination,
        authority,
    };
    let cpi_ctx =
        CpiContext::new_with_signer(token_program.to_account_info(), accounts, signer_seeds);
    token_interface::close_account(cpi_ctx)
}
