use anchor_lang::prelude::*;
use crate::state::Account28;

#[derive(Accounts)]
pub struct UseAccount28<'info> {
    #[account(mut)]
    pub account: Account<'info, Account28>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount28>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
