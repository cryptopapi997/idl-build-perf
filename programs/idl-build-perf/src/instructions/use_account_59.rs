use anchor_lang::prelude::*;
use crate::state::Account59;

#[derive(Accounts)]
pub struct UseAccount59<'info> {
    #[account(mut)]
    pub account: Account<'info, Account59>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount59>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
