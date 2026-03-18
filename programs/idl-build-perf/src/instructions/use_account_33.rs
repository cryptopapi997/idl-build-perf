use anchor_lang::prelude::*;
use crate::state::Account33;

#[derive(Accounts)]
pub struct UseAccount33<'info> {
    #[account(mut)]
    pub account: Account<'info, Account33>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount33>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
