use crate::Result;

/// Required as we send futures to threads. The type system can't statically prove that in fact
/// these connections will only ever be created while already in the thread they should execute on.
/// Also no one can prevent futures from being resumed in after having been send to a different thread.
pub type ThreadSafeConnection = std::sync::Arc<parking_lot::Mutex<rusqlite::Connection>>;

pub fn new_key_value_query_old_to_new<'conn>(
    table_name: &str,
    connection: &'conn rusqlite::Connection,
) -> Result<rusqlite::Statement<'conn>> {
    Ok(connection.prepare(&format!("SELECT key,data FROM {} ORDER BY _rowid_ ASC", table_name))?)
}

pub fn new_key_value_insertion<'conn>(
    table_name: &str,
    connection: &'conn rusqlite::Connection,
) -> Result<rusqlite::Statement<'conn>> {
    Ok(connection.prepare(&format!("REPLACE INTO '{}' (key, data) VALUES (?1, ?2)", table_name))?)
}

pub fn key_value_iter<'stm, 'conn, StorageItem>(
    statement: &'stm mut rusqlite::Statement<'conn>,
) -> Result<impl Iterator<Item = Result<(String, StorageItem)>> + 'stm>
where
    StorageItem: for<'a> From<&'a [u8]>,
{
    Ok(statement
        .query_map([], |r| {
            let key = r.get::<_, String>(0)?;
            let data = r.get::<_, Vec<u8>>(1)?;
            Ok((key, StorageItem::from(data.as_slice())))
        })?
        .map(|r| r.map_err(Into::into)))
}
