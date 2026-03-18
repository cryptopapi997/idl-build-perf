use anchor_lang::prelude::*;
use crate::state::Account11;

#[derive(Accounts)]
pub struct UseAccount11<'info> {
    #[account(mut)]
    pub account: Account<'info, Account11>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount11>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
