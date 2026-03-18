use anchor_lang::prelude::*;
use crate::state::Account21;

#[derive(Accounts)]
pub struct UseAccount21<'info> {
    #[account(mut)]
    pub account: Account<'info, Account21>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount21>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
