use anchor_lang::prelude::*;
use anchor_lang::prelude::InterfaceAccount;
use anchor_spl::{
    token::spl_token,
    token_2022::spl_token_2022::{
        self,
        extension::{BaseStateWithExtensions, ExtensionType, StateWithExtensions},
    },
    token_interface::{Mint},
};
use anchor_spl::token_interface::{transfer_checked, TransferChecked};


pub fn is_supported_quote_mint(mint_account: &InterfaceAccount<Mint>) -> Result<bool> {
    let mint_info = mint_account.to_account_info();

    // Check if mint is from legacy token program - if so, allow it
    if mint_info.owner == &spl_token::ID {
        return Ok(true);
    }

    // For Token 2022 program, check extensions
    let mint_data = mint_info.try_borrow_data()?;
    let mint = StateWithExtensions::<spl_token_2022::state::Mint>::unpack(&mint_data)?;
    let extensions = mint.get_extension_types()?;

    // Only two token extensions are supported not fee type extensions 
    for e in extensions {
        if e != ExtensionType::MetadataPointer && e != ExtensionType::TokenMetadata {
            return Ok(false);
        }
    }
    Ok(true)
}



pub fn transfer_token_from_user<'info>(amount: u128, signer_vault: AccountInfo<'info>, mint: AccountInfo<'info>, signer: AccountInfo<'info>,token_program: AccountInfo<'info>, target_vault: AccountInfo<'info>,mint_decimals: u8) -> Result<()> {
    let ctx = CpiContext::new(
        token_program.to_account_info(),
        TransferChecked {
            from: signer_vault.to_account_info(),
            to: target_vault,
            mint: mint.to_account_info(),
            authority: signer.to_account_info(),
        },
    );

    transfer_checked(ctx, amount as u64, mint_decimals)
}



pub fn transfer_token_from_stableswap<'info>(
    amount: u128,
    from_vault: AccountInfo<'info>,
    to_vault: AccountInfo<'info>,
    mint: AccountInfo<'info>,
    stableswap_authority: AccountInfo<'info>,
    token_program: AccountInfo<'info>,
    mint_decimals: u8,
    signer_seeds: &[&[&[u8]]],
) -> Result<()> {
    let ctx = CpiContext::new_with_signer(
        token_program,
        TransferChecked {
            from: from_vault,
            to: to_vault,
            mint,
            authority: stableswap_authority,
        },
        signer_seeds,
    );

    transfer_checked(ctx, amount as u64, mint_decimals)
}

pub fn sort_mints(mint_a: Pubkey, mint_b: Pubkey) -> (Pubkey, Pubkey) {
    if mint_a < mint_b {
        (mint_a, mint_b)
    } else {
        (mint_b, mint_a)
    }
}
