use anchor_lang::prelude::*;
use crate::state::Account76;

#[derive(Accounts)]
pub struct UseAccount76<'info> {
    #[account(mut)]
    pub account: Account<'info, Account76>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount76>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
