// use crate::utils::LinkStatus;
// use crate::utils::LinkStatus::*;

// pub const fn get_status_message(status: LinkStatus) -> &'static str {
//     let msg = match status {
//         Error => "Some error occurred",
//         ENoFile => "No corresponding file in scripts directory",
//         EInvalidFile => "File exists in links dir, but is not a link",
//         EInvalidLink => "File exists in links dir, but links to other target",
//         ValidLink => "File exists in links dir and links to target in scripts directory",
//         ValidNoLink => "File does not exist in links dir",
//     };
//     msg
// }
