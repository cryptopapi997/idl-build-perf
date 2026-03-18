use anchor_lang::prelude::*;
use crate::state::Account63;

#[derive(Accounts)]
pub struct UseAccount63<'info> {
    #[account(mut)]
    pub account: Account<'info, Account63>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount63>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
