use anchor_lang::prelude::*;
use crate::state::Account19;

#[derive(Accounts)]
pub struct UseAccount19<'info> {
    #[account(mut)]
    pub account: Account<'info, Account19>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount19>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
