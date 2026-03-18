use anchor_lang::prelude::*;
use crate::state::Account58;

#[derive(Accounts)]
pub struct UseAccount58<'info> {
    #[account(mut)]
    pub account: Account<'info, Account58>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount58>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
