// Bring in Anchor's core types, macros, Result, Pubkey, and require! helpers.
use anchor_lang::prelude::*;
// Bring in SPL Token helpers so we can validate mints/vaults and transfer tokens.
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

// Program ID generated for your Float project in Solana Playground.
declare_id!("8pi8RVtncEwfTH99KHae8KECQEwi1cKUbj7kbQeJshVG");

// Basis points: 1,000 / 10,000 = 10% collateral required from the buyer.
const COLLATERAL_BPS: u128 = 1_000;
// Maximum grace period allowed after due date (30 days in seconds).
const MAX_GRACE_SECS: i64 = 30 * 24 * 60 * 60;
// Maximum byte length for the short invoice memo.
const MAX_MEMO_LEN: usize = 48;

#[program]
pub mod float {
    use super::*;

    /// Supplier lists an invoice and sets the collateral target.
    pub fn create_invoice(
        ctx: Context<CreateInvoice>,
        invoice_id: u64,
        buyer: Pubkey,
        amount: u64,
        advance: u64,
        due_ts: i64,
        grace_secs: i64,
        memo: String,
    ) -> Result<()> {
        // Read current Solana cluster time in Unix seconds.
        let now = Clock::get()?.unix_timestamp;
        let supplier_key = ctx.accounts.supplier.key();
        let mint_key = ctx.accounts.mint.key();

        // Guardrails: reject invalid amounts, past due dates, bad grace windows, long memos, or self-invoices.
        require!(amount > 0, FloatError::InvalidAmount);
        require!(advance > 0 && advance < amount, FloatError::InvalidAdvance);
        require!(due_ts > now, FloatError::DueDateInPast);
        require!(
            grace_secs >= 0 && grace_secs <= MAX_GRACE_SECS,
            FloatError::InvalidGrace
        );
        require!(memo.len() <= MAX_MEMO_LEN, FloatError::MemoTooLong);
        require_keys_neq!(buyer, supplier_key, FloatError::SelfInvoice);

        // Widen to u128 before multiplying to avoid overflow, then convert back to u64.
        let collateral = ((amount as u128)
            .checked_mul(COLLATERAL_BPS)
            .ok_or(FloatError::MathOverflow)?
            / 10_000) as u64;
        require!(collateral > 0, FloatError::InvalidAmount);

        // Derive the invoice PDA bump so later instructions can verify/sign for this PDA.
        let (_, bump) = Pubkey::find_program_address(
            &[b"invoice", supplier_key.as_ref(), &invoice_id.to_le_bytes()],
            ctx.program_id,
        );

        // Borrow the initialized invoice account mutably and populate its fields.
        let inv = &mut ctx.accounts.invoice;
        inv.supplier = supplier_key;
        inv.buyer = buyer;
        inv.mint = mint_key;
        inv.invoice_id = invoice_id;
        inv.amount = amount;
        inv.advance = advance;
        inv.collateral = collateral;
        inv.due_ts = due_ts;
        inv.grace_secs = grace_secs;
        inv.created_ts = now;
        inv.status = Status::Created;
        // Default pubkey means no lender holds the receipt yet.
        inv.holder = Pubkey::default();
        inv.bump = bump;
        inv.memo = memo;

        Ok(())
    }

    /// Buyer accepts the invoice and locks collateral into a PDA-owned token vault.
    pub fn accept_invoice(ctx: Context<AcceptInvoice>) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        require!(now < ctx.accounts.invoice.due_ts, FloatError::InvoiceExpired);

        // Build a Cross-Program Invocation (CPI) to ask the SPL Token program to move funds.
        let cpi = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.buyer_token.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
                authority: ctx.accounts.buyer.to_account_info(),
            },
        );
        // `?` propagates any token transfer error and aborts the transaction.
        token::transfer(cpi, ctx.accounts.invoice.collateral)?;

        ctx.accounts.invoice.status = Status::Accepted;
        Ok(())
    }

    /// Supplier cancels an invoice before any buyer accepts it.
    pub fn cancel_invoice(ctx: Context<CancelInvoice>) -> Result<()> {
        ctx.accounts.invoice.status = Status::Cancelled;
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(invoice_id: u64)]
pub struct CreateInvoice<'info> {
    // `mut` because paying account rent reduces the supplier's SOL balance.
    #[account(mut)]
    pub supplier: Signer<'info>,
    pub mint: Account<'info, Mint>,
    #[account(
        init,
        payer = supplier,
        space = Invoice::SIZE,
        seeds = [b"invoice", supplier.key().as_ref(), &invoice_id.to_le_bytes()],
        bump
    )]
    pub invoice: Account<'info, Invoice>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AcceptInvoice<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,
    #[account(
        mut,
        has_one = buyer,
        constraint = invoice.status == Status::Created @ FloatError::BadStatus
    )]
    pub invoice: Account<'info, Invoice>,
    #[account(address = invoice.mint)]
    pub mint: Account<'info, Mint>,
    #[account(mut, token::mint = mint, token::authority = buyer)]
    pub buyer_token: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = buyer,
        seeds = [b"vault", invoice.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = invoice
    )]
    pub vault: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CancelInvoice<'info> {
    pub supplier: Signer<'info>,
    #[account(
        mut,
        has_one = supplier,
        constraint = invoice.status == Status::Created @ FloatError::BadStatus
    )]
    pub invoice: Account<'info, Invoice>,
}

#[account]
pub struct Invoice {
    pub supplier: Pubkey,
    pub buyer: Pubkey,
    pub mint: Pubkey,
    pub holder: Pubkey,
    pub invoice_id: u64,
    pub amount: u64,
    pub advance: u64,
    pub collateral: u64,
    pub due_ts: i64,
    pub grace_secs: i64,
    pub created_ts: i64,
    pub status: Status,
    pub bump: u8,
    pub memo: String,
}

impl Invoice {
    // 8-byte Anchor discriminator + 4 Pubkeys (128) + 7 8-byte numbers (56) + Status (1) + bump (1) + String prefix/max bytes (52).
    pub const SIZE: usize = 8 + (32 * 4) + (8 * 7) + 1 + 1 + (4 + MAX_MEMO_LEN);
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Created,
    Accepted,
    Funded,
    Repaid,
    Defaulted,
    Cancelled,
}

#[error_code]
pub enum FloatError {
    #[msg("Amount must be greater than zero")]
    InvalidAmount,
    #[msg("Advance must be above zero and below the invoice amount")]
    InvalidAdvance,
    #[msg("Due date must be in the future")]
    DueDateInPast,
    #[msg("Grace period must be between 0 and 30 days")]
    InvalidGrace,
    #[msg("Memo is too long (max 48 bytes)")]
    MemoTooLong,
    #[msg("Supplier and buyer must be different wallets")]
    SelfInvoice,
    #[msg("Invoice is not in the right status for this action")]
    BadStatus,
    #[msg("This invoice is past its due date")]
    InvoiceExpired,
    #[msg("Math overflow")]
    MathOverflow,
}