use anchor_lang::prelude::*;
use crate::state::Account23;

#[derive(Accounts)]
pub struct UseAccount23<'info> {
    #[account(mut)]
    pub account: Account<'info, Account23>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount23>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
