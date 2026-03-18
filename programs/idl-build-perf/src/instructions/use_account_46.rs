use anchor_lang::prelude::*;
use crate::state::Account46;

#[derive(Accounts)]
pub struct UseAccount46<'info> {
    #[account(mut)]
    pub account: Account<'info, Account46>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount46>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
