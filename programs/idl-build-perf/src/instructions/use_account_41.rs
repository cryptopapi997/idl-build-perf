use anchor_lang::prelude::*;
use crate::state::Account41;

#[derive(Accounts)]
pub struct UseAccount41<'info> {
    #[account(mut)]
    pub account: Account<'info, Account41>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount41>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
