use anchor_lang::prelude::*;
use crate::state::Account75;

#[derive(Accounts)]
pub struct UseAccount75<'info> {
    #[account(mut)]
    pub account: Account<'info, Account75>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount75>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
