use anchor_lang::prelude::*;
use crate::state::Account10;

#[derive(Accounts)]
pub struct UseAccount10<'info> {
    #[account(mut)]
    pub account: Account<'info, Account10>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount10>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
