use anchor_lang::prelude::*;
use crate::state::Account50;

#[derive(Accounts)]
pub struct UseAccount50<'info> {
    #[account(mut)]
    pub account: Account<'info, Account50>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount50>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
