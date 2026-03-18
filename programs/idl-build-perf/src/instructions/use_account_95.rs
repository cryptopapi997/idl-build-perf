use anchor_lang::prelude::*;
use crate::state::Account95;

#[derive(Accounts)]
pub struct UseAccount95<'info> {
    #[account(mut)]
    pub account: Account<'info, Account95>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount95>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
