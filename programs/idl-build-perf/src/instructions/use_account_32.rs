use anchor_lang::prelude::*;
use crate::state::Account32;

#[derive(Accounts)]
pub struct UseAccount32<'info> {
    #[account(mut)]
    pub account: Account<'info, Account32>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount32>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
