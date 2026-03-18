use anchor_lang::prelude::*;
use crate::state::Account96;

#[derive(Accounts)]
pub struct UseAccount96<'info> {
    #[account(mut)]
    pub account: Account<'info, Account96>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount96>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
