use anchor_lang::prelude::*;
use crate::state::Account93;

#[derive(Accounts)]
pub struct UseAccount93<'info> {
    #[account(mut)]
    pub account: Account<'info, Account93>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount93>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
