use anchor_lang::prelude::*;
use crate::state::Account56;

#[derive(Accounts)]
pub struct UseAccount56<'info> {
    #[account(mut)]
    pub account: Account<'info, Account56>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount56>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
