use anchor_lang::prelude::*;
use crate::state::Account5;

#[derive(Accounts)]
pub struct UseAccount5<'info> {
    #[account(mut)]
    pub account: Account<'info, Account5>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount5>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
