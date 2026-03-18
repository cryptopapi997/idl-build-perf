use anchor_lang::prelude::*;
use crate::state::Account97;

#[derive(Accounts)]
pub struct UseAccount97<'info> {
    #[account(mut)]
    pub account: Account<'info, Account97>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount97>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
