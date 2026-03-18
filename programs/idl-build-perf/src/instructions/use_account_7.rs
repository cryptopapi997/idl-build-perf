use anchor_lang::prelude::*;
use crate::state::Account7;

#[derive(Accounts)]
pub struct UseAccount7<'info> {
    #[account(mut)]
    pub account: Account<'info, Account7>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount7>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
