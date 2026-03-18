use anchor_lang::prelude::*;
use crate::state::Account49;

#[derive(Accounts)]
pub struct UseAccount49<'info> {
    #[account(mut)]
    pub account: Account<'info, Account49>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount49>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
