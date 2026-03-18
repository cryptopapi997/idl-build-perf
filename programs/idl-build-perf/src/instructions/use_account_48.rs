use anchor_lang::prelude::*;
use crate::state::Account48;

#[derive(Accounts)]
pub struct UseAccount48<'info> {
    #[account(mut)]
    pub account: Account<'info, Account48>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount48>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
