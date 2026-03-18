use anchor_lang::prelude::*;
use crate::state::Account55;

#[derive(Accounts)]
pub struct UseAccount55<'info> {
    #[account(mut)]
    pub account: Account<'info, Account55>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount55>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
