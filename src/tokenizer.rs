mod parse {
    pub fn tokenize(input: &str) -> Vec<String> {
        let mut tokens = Vec::new();
        let mut token = String::new();

        for c in input.chars() {
            if !(c == ' ' || c == '\n') {
                token.push(c);
            }
            else if !token.is_empty() {
                tokens.push(std::mem::take(&mut token));
            }
        }

        if !token.is_empty() {
            tokens.push(std::mem::take(&mut token));
        }

        tokens
    }
}