use anchor_lang::prelude::*;
use crate::state::Account2;

#[derive(Accounts)]
pub struct UseAccount2<'info> {
    #[account(mut)]
    pub account: Account<'info, Account2>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount2>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
