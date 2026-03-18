use anchor_lang::prelude::*;
use crate::state::Account71;

#[derive(Accounts)]
pub struct UseAccount71<'info> {
    #[account(mut)]
    pub account: Account<'info, Account71>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount71>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
