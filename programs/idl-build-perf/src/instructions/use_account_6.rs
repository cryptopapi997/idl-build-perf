use anchor_lang::prelude::*;
use crate::state::Account6;

#[derive(Accounts)]
pub struct UseAccount6<'info> {
    #[account(mut)]
    pub account: Account<'info, Account6>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount6>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
