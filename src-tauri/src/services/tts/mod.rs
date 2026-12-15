pub mod azure;
pub mod msedge;
pub mod qwen;
pub mod tiktok;
pub mod windows;

use quick_xml::escape::escape;

pub struct Speech<'a> {
    pub text: &'a str,
    pub raw_ssml: bool,
    pub speaker: &'a str,
    pub language: &'a str,
    pub rate: i32,
    pub pitch: i32,
}

impl Speech<'_> {
    pub fn azure_ssml(&self, style: &str, role: &str) -> String {
        if self.raw_ssml {
            return self.text.to_owned();
        }
        let mut body = format!(
            r#"<prosody rate="{:+}%" pitch="{:+}%">{}</prosody>"#,
            self.rate,
            self.pitch,
            escape(self.text)
        );
        if !style.is_empty() || !role.is_empty() {
            body = format!(
                r#"<mstts:express-as style="{}" role="{}">{body}</mstts:express-as>"#,
                escape(style),
                escape(role)
            );
        }
        format!(
            r#"<speak version="1.0" xmlns="http://www.w3.org/2001/10/synthesis" xmlns:mstts="http://www.w3.org/2001/mstts" xml:lang="{}"><voice name="{}">{body}</voice></speak>"#,
            escape(self.language),
            escape(self.speaker)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Speech;

    fn speech(text: &str) -> Speech<'_> {
        Speech {
            text,
            raw_ssml: false,
            speaker: "A\"B",
            language: "en-US",
            rate: -10,
            pitch: 5,
        }
    }

    #[test]
    fn azure_escapes_text_and_attributes() {
        let input = speech("a & b < c > d");
        let xml = input.azure_ssml("happy", "Girl");
        assert!(xml.contains("a &amp; b &lt; c &gt; d"));
        assert!(xml.contains(r#"name="A&quot;B""#));
        assert!(xml.contains(r#"rate="-10%" pitch="+5%""#));
        assert!(xml.contains(r#"style="happy" role="Girl""#));
        assert!(!input.azure_ssml("", "").contains("express-as"));
    }

    #[test]
    fn raw_ssml_passes_through_unchanged() {
        let mut input = speech("<speak>a &amp; b</speak>");
        input.raw_ssml = true;
        assert_eq!(input.azure_ssml("happy", ""), input.text);
    }
}
