pub enum StorageCommand<'a> {
    Play(&'a str),
    Previous,
    Next,
}
