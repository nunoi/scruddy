pub mod filedata {
    use std::cmp::Ordering;

    #[derive(Debug)]
    pub struct FileData {
        pub filename: String,
        pub path: String,
        pub insrc: bool,
        pub indest: bool,
        pub isdir: bool,
        pub islink: bool,
    }

    impl Ord for FileData {
        fn cmp(&self, other: &Self) -> Ordering {
            self.filename.cmp(&other.filename)
        }
    }

    impl PartialOrd for FileData {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    impl PartialEq for FileData {
        fn eq(&self, other: &Self) -> bool {
            self.filename == other.filename
        }
    }

    impl Eq for FileData {}
}
