use anchor_lang::prelude::*;
use crate::state::Account16;

#[derive(Accounts)]
pub struct UseAccount16<'info> {
    #[account(mut)]
    pub account: Account<'info, Account16>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount16>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
