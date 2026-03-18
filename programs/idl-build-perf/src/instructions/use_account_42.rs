use anchor_lang::prelude::*;
use crate::state::Account42;

#[derive(Accounts)]
pub struct UseAccount42<'info> {
    #[account(mut)]
    pub account: Account<'info, Account42>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount42>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
