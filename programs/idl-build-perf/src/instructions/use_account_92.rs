use anchor_lang::prelude::*;
use crate::state::Account92;

#[derive(Accounts)]
pub struct UseAccount92<'info> {
    #[account(mut)]
    pub account: Account<'info, Account92>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount92>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
