use anchor_lang::prelude::*;
use crate::state::Account17;

#[derive(Accounts)]
pub struct UseAccount17<'info> {
    #[account(mut)]
    pub account: Account<'info, Account17>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount17>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
