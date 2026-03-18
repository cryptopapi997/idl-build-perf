use anchor_lang::prelude::*;
use crate::state::Account62;

#[derive(Accounts)]
pub struct UseAccount62<'info> {
    #[account(mut)]
    pub account: Account<'info, Account62>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount62>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
