use anchor_lang::prelude::*;
use crate::state::Account25;

#[derive(Accounts)]
pub struct UseAccount25<'info> {
    #[account(mut)]
    pub account: Account<'info, Account25>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount25>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
