use anchor_lang::prelude::*;
use crate::state::Account64;

#[derive(Accounts)]
pub struct UseAccount64<'info> {
    #[account(mut)]
    pub account: Account<'info, Account64>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount64>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
