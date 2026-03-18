use anchor_lang::prelude::*;
use crate::state::Account43;

#[derive(Accounts)]
pub struct UseAccount43<'info> {
    #[account(mut)]
    pub account: Account<'info, Account43>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount43>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
