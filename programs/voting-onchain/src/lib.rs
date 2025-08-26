use anchor_lang::prelude::*;

declare_id!("Dce5zAktQFKLCLxZjRfLCVD5Q5EsTk6soXSQbAk4mJ7z");

#[program]
pub mod voting_onchain {
    use super::*;
    pub fn init_vote_bank(ctx: Context<InitVote>) -> Result<()> {
        // Open vote bank for public to vote on our favourite "GM" or "GN"
        ctx.accounts.vote_account.is_open_to_vote = true;
        Ok(())
    }

    pub fn gib_vote(ctx: Context<GibVote>, vote_type: u8) -> Result<()> {
        match vote_type {
            0 => {
                msg!("Voted for GM 🤝");
                ctx.accounts.vote_account.gm += 1;
            },
            1 => {
                msg!("Voted for GN 🤞");
                ctx.accounts.vote_account.gn += 1;
            },
            _ => return Err(ErrorCode::InvalidVoteType.into()),
        };
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitVote<'info> {
    // Making a global account for storing votes
    #[account(
        init, 
        payer = signer, 
        space = 8 + 1 + 8 + 8, 
    )] 
    pub vote_account: Account<'info, VoteBank>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}


#[account]
#[derive(Default)]
pub struct VoteBank {
    is_open_to_vote: bool,
    gm: u64, 
    gn: u64,
}


#[derive(Accounts)]
pub struct GibVote<'info> {
    // we are going to store users vote in this account. Hence marking it as mutable(mut), 
    #[account(mut)] 
    pub vote_account: Account<'info, VoteBank>,
    pub signer: Signer<'info>,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid vote type")]
    InvalidVoteType,
}