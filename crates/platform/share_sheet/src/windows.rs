/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:26.021958
+ Revised: 	2026/12/05 21:44:43.316059
*/

//! Windows: a "save as" dialog, then the file written where the person chose.

use crate::{Delivery, ShareError, SharedFile, failed};

pub async fn save_as(file: &SharedFile<'_>) -> Result<Delivery, ShareError> {
    let ext = file.name.rsplit_once('.').map_or("", |(_, ext)| ext);
    let picked = rfd::AsyncFileDialog::new()
        .set_file_name(file.name)
        .add_filter(ext, &[ext])
        .save_file()
        .await;
    let Some(target) = picked else {
        return Ok(Delivery::Cancelled);
    };
    std::fs::write(target.path(), file.bytes).map_err(|e| failed(file, e))?;
    Ok(Delivery::Saved)
}
