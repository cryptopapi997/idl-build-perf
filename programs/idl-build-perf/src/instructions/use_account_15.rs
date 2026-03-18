use anchor_lang::prelude::*;
use crate::state::Account15;

#[derive(Accounts)]
pub struct UseAccount15<'info> {
    #[account(mut)]
    pub account: Account<'info, Account15>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount15>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
