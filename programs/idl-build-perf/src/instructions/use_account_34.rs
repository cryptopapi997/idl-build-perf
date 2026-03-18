use anchor_lang::prelude::*;
use crate::state::Account34;

#[derive(Accounts)]
pub struct UseAccount34<'info> {
    #[account(mut)]
    pub account: Account<'info, Account34>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount34>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
