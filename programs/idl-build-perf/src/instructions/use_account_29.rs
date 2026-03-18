use anchor_lang::prelude::*;
use crate::state::Account29;

#[derive(Accounts)]
pub struct UseAccount29<'info> {
    #[account(mut)]
    pub account: Account<'info, Account29>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount29>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
