use anchor_lang::prelude::*;
use crate::state::Account22;

#[derive(Accounts)]
pub struct UseAccount22<'info> {
    #[account(mut)]
    pub account: Account<'info, Account22>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount22>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
