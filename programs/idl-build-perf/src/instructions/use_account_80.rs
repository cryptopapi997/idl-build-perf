use anchor_lang::prelude::*;
use crate::state::Account80;

#[derive(Accounts)]
pub struct UseAccount80<'info> {
    #[account(mut)]
    pub account: Account<'info, Account80>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount80>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
