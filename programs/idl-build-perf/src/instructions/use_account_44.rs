use anchor_lang::prelude::*;
use crate::state::Account44;

#[derive(Accounts)]
pub struct UseAccount44<'info> {
    #[account(mut)]
    pub account: Account<'info, Account44>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount44>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
