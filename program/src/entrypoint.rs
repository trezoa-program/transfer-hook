//! Program entrypoint

use {
    crate::processor, trezoa_account_info::AccountInfo, trezoa_msg::msg,
    trezoa_program_error::ProgramResult, trezoa_pubkey::Pubkey,
    tpl_transfer_hook_interface::error::TransferHookError,
};

trezoa_program_entrypoint::entrypoint!(process_instruction);
fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    if let Err(error) = processor::process(program_id, accounts, instruction_data) {
        msg!(error.to_str::<TransferHookError>());
        return Err(error);
    }
    Ok(())
}
