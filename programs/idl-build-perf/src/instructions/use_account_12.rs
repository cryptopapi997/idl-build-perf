use anchor_lang::prelude::*;
use crate::state::Account12;

#[derive(Accounts)]
pub struct UseAccount12<'info> {
    #[account(mut)]
    pub account: Account<'info, Account12>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount12>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
