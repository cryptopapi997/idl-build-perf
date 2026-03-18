use anchor_lang::prelude::*;
use crate::state::Account83;

#[derive(Accounts)]
pub struct UseAccount83<'info> {
    #[account(mut)]
    pub account: Account<'info, Account83>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount83>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
