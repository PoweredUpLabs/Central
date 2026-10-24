//! File, image, audio, video, and PDF objects shown as a link or an embed.
//! Dewey: `CVS.BLK.240.201.DSK`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaObjectKind {
    File,
    Image,
    Audio,
    Video,
    Pdf,
}

impl MediaObjectKind {
    pub fn token(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Image => "image",
            Self::Audio => "audio",
            Self::Video => "video",
            Self::Pdf => "pdf",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::File => "File",
            Self::Image => "Image",
            Self::Audio => "Audio",
            Self::Video => "Video",
            Self::Pdf => "PDF",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaPresentation {
    Link,
    Embed,
}

impl MediaPresentation {
    pub fn token(self) -> &'static str {
        match self {
            Self::Link => "link",
            Self::Embed => "embed",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Link => "link",
            Self::Embed => "embed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaObjectView {
    pub kind: MediaObjectKind,
    pub title: String,
    pub presentation: MediaPresentation,
}

pub fn central_media_objects() -> Vec<MediaObjectView> {
    vec![
        MediaObjectView {
            kind: MediaObjectKind::File,
            title: "Field notes.txt".to_string(),
            presentation: MediaPresentation::Link,
        },
        MediaObjectView {
            kind: MediaObjectKind::Image,
            title: "Cover.png".to_string(),
            presentation: MediaPresentation::Link,
        },
        MediaObjectView {
            kind: MediaObjectKind::Audio,
            title: "Voice memo.wav".to_string(),
            presentation: MediaPresentation::Link,
        },
        MediaObjectView {
            kind: MediaObjectKind::Video,
            title: "Walkthrough.mp4".to_string(),
            presentation: MediaPresentation::Link,
        },
        MediaObjectView {
            kind: MediaObjectKind::Pdf,
            title: "Spec.pdf".to_string(),
            presentation: MediaPresentation::Link,
        },
    ]
}

pub fn presentation_summary(items: &[MediaObjectView]) -> String {
    items
        .iter()
        .map(|item| format!("{}:{}", item.kind.token(), item.presentation.token()))
        .collect::<Vec<_>>()
        .join(",")
}

pub fn toggle_media_presentation(items: &mut [MediaObjectView]) {
    for item in items.iter_mut() {
        item.presentation = match item.presentation {
            MediaPresentation::Link => MediaPresentation::Embed,
            MediaPresentation::Embed => MediaPresentation::Link,
        };
    }
}

pub fn media_body(items: &[MediaObjectView]) -> String {
    let mode = items
        .first()
        .map(|item| item.presentation.label())
        .unwrap_or("link");
    format!("File, Image, Audio, Video, and PDF are shown as a {mode}.")
}

pub fn media_action_label(items: &[MediaObjectView]) -> &'static str {
    match items.first().map(|item| item.presentation) {
        Some(MediaPresentation::Embed) => "Show as link",
        Some(MediaPresentation::Link) | None => "Show as embed",
    }
}
