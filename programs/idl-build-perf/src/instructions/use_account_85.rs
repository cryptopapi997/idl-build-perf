use anchor_lang::prelude::*;
use crate::state::Account85;

#[derive(Accounts)]
pub struct UseAccount85<'info> {
    #[account(mut)]
    pub account: Account<'info, Account85>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount85>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
