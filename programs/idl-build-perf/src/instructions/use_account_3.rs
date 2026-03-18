use anchor_lang::prelude::*;
use crate::state::Account3;

#[derive(Accounts)]
pub struct UseAccount3<'info> {
    #[account(mut)]
    pub account: Account<'info, Account3>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount3>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
