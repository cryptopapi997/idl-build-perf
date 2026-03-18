use anchor_lang::prelude::*;
use crate::state::Account78;

#[derive(Accounts)]
pub struct UseAccount78<'info> {
    #[account(mut)]
    pub account: Account<'info, Account78>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount78>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
