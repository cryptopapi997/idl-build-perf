use anchor_lang::prelude::*;
use crate::state::Account65;

#[derive(Accounts)]
pub struct UseAccount65<'info> {
    #[account(mut)]
    pub account: Account<'info, Account65>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount65>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
