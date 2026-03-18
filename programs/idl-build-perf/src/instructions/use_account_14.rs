use anchor_lang::prelude::*;
use crate::state::Account14;

#[derive(Accounts)]
pub struct UseAccount14<'info> {
    #[account(mut)]
    pub account: Account<'info, Account14>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount14>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
