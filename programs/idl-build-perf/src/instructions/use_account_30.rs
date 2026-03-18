use anchor_lang::prelude::*;
use crate::state::Account30;

#[derive(Accounts)]
pub struct UseAccount30<'info> {
    #[account(mut)]
    pub account: Account<'info, Account30>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount30>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
