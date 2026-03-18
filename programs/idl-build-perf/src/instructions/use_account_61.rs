use anchor_lang::prelude::*;
use crate::state::Account61;

#[derive(Accounts)]
pub struct UseAccount61<'info> {
    #[account(mut)]
    pub account: Account<'info, Account61>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount61>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
