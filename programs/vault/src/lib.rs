use anchor_lang::prelude::*;

declare_id!("BgD5yNHM8bCR6HaKQpDmAhzLZEQ9kY4AtJq52d7NSyQ");

#[program]

pub mod vault {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
