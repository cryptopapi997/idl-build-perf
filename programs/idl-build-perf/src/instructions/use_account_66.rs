use anchor_lang::prelude::*;
use crate::state::Account66;

#[derive(Accounts)]
pub struct UseAccount66<'info> {
    #[account(mut)]
    pub account: Account<'info, Account66>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount66>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
