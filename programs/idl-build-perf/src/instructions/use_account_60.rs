use anchor_lang::prelude::*;
use crate::state::Account60;

#[derive(Accounts)]
pub struct UseAccount60<'info> {
    #[account(mut)]
    pub account: Account<'info, Account60>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount60>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
