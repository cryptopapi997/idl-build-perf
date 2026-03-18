use anchor_lang::prelude::*;
use crate::state::Account57;

#[derive(Accounts)]
pub struct UseAccount57<'info> {
    #[account(mut)]
    pub account: Account<'info, Account57>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount57>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
