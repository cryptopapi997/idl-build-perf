use anchor_lang::prelude::*;
use crate::state::Account47;

#[derive(Accounts)]
pub struct UseAccount47<'info> {
    #[account(mut)]
    pub account: Account<'info, Account47>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount47>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
