use anchor_lang::prelude::*;
use crate::state::Account79;

#[derive(Accounts)]
pub struct UseAccount79<'info> {
    #[account(mut)]
    pub account: Account<'info, Account79>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount79>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
