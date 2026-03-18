use anchor_lang::prelude::*;
use crate::state::Account20;

#[derive(Accounts)]
pub struct UseAccount20<'info> {
    #[account(mut)]
    pub account: Account<'info, Account20>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount20>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
