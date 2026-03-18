use anchor_lang::prelude::*;
use crate::state::Account51;

#[derive(Accounts)]
pub struct UseAccount51<'info> {
    #[account(mut)]
    pub account: Account<'info, Account51>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount51>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
