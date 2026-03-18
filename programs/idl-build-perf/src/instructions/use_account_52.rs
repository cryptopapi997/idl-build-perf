use anchor_lang::prelude::*;
use crate::state::Account52;

#[derive(Accounts)]
pub struct UseAccount52<'info> {
    #[account(mut)]
    pub account: Account<'info, Account52>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount52>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
