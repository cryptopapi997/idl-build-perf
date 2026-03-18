use anchor_lang::prelude::*;
use crate::state::Account54;

#[derive(Accounts)]
pub struct UseAccount54<'info> {
    #[account(mut)]
    pub account: Account<'info, Account54>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount54>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
