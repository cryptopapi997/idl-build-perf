use anchor_lang::prelude::*;
use crate::state::Account68;

#[derive(Accounts)]
pub struct UseAccount68<'info> {
    #[account(mut)]
    pub account: Account<'info, Account68>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount68>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
