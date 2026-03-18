use anchor_lang::prelude::*;
use crate::state::Account67;

#[derive(Accounts)]
pub struct UseAccount67<'info> {
    #[account(mut)]
    pub account: Account<'info, Account67>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount67>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
