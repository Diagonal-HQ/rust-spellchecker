pub trait LocaleLowercase {
    fn to_locale_lowercase(&self) -> String;
}

impl LocaleLowercase for str {
    fn to_locale_lowercase(&self) -> String {
        self.chars()
            .flat_map(char::to_lowercase)
            .map(|character| {
                if matches!(character, '’' | '`') {
                    '\''
                } else {
                    character
                }
            })
            .collect()
    }
}
