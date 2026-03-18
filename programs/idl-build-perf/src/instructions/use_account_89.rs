use anchor_lang::prelude::*;
use crate::state::Account89;

#[derive(Accounts)]
pub struct UseAccount89<'info> {
    #[account(mut)]
    pub account: Account<'info, Account89>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount89>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
