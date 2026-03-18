use anchor_lang::prelude::*;
use crate::state::Account27;

#[derive(Accounts)]
pub struct UseAccount27<'info> {
    #[account(mut)]
    pub account: Account<'info, Account27>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount27>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
