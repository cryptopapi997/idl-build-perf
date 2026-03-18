use anchor_lang::prelude::*;
use crate::state::Account99;

#[derive(Accounts)]
pub struct UseAccount99<'info> {
    #[account(mut)]
    pub account: Account<'info, Account99>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount99>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
