use anchor_lang::prelude::*;
use crate::state::Account45;

#[derive(Accounts)]
pub struct UseAccount45<'info> {
    #[account(mut)]
    pub account: Account<'info, Account45>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount45>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
