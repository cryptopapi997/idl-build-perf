use anchor_lang::prelude::*;
use crate::state::Account77;

#[derive(Accounts)]
pub struct UseAccount77<'info> {
    #[account(mut)]
    pub account: Account<'info, Account77>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount77>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
