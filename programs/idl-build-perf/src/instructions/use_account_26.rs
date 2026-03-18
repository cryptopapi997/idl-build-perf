use anchor_lang::prelude::*;
use crate::state::Account26;

#[derive(Accounts)]
pub struct UseAccount26<'info> {
    #[account(mut)]
    pub account: Account<'info, Account26>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount26>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
