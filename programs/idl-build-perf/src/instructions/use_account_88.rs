use anchor_lang::prelude::*;
use crate::state::Account88;

#[derive(Accounts)]
pub struct UseAccount88<'info> {
    #[account(mut)]
    pub account: Account<'info, Account88>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount88>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
