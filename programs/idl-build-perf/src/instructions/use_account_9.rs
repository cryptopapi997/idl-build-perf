use anchor_lang::prelude::*;
use crate::state::Account9;

#[derive(Accounts)]
pub struct UseAccount9<'info> {
    #[account(mut)]
    pub account: Account<'info, Account9>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount9>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
