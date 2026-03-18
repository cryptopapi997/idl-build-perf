use anchor_lang::prelude::*;
use crate::state::Account73;

#[derive(Accounts)]
pub struct UseAccount73<'info> {
    #[account(mut)]
    pub account: Account<'info, Account73>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount73>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
