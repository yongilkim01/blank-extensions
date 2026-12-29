//! Shows one message when it is activated. The text is the setting `hello.text`.

use blank_extension::{Extension, Result, configuration, messages};

#[derive(Default)]
struct Hello;

impl Extension for Hello {
    fn activate(&mut self) -> Result<()> {
        let text: Option<String> = configuration::get("hello.text")?;
        messages::show_information_message(&text.unwrap_or_default(), &[])?;
        Ok(())
    }
}

blank_extension::export!(Hello);
