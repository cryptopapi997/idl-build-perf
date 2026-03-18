use anchor_lang::prelude::*;
use crate::state::Account87;

#[derive(Accounts)]
pub struct UseAccount87<'info> {
    #[account(mut)]
    pub account: Account<'info, Account87>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount87>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
