use anchor_lang::prelude::*;
use crate::state::Account81;

#[derive(Accounts)]
pub struct UseAccount81<'info> {
    #[account(mut)]
    pub account: Account<'info, Account81>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount81>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
