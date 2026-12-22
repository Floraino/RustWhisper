mod direct;
mod youtube;

use anyhow::{Context, Result, ensure};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};
use url::Url;

const MAX_BYTES: u64 = 500_000_000;
use super::decode::MAX_SECONDS;

pub struct Link(Kind);

enum Kind {
    Direct(Url),
    Youtube(String),
}

fn youtube_id(url: &Url) -> Option<&str> {
    let path = url.path();
    if url.host_str()?.trim_end_matches('.') == "youtu.be" {
        return path.strip_prefix('/');
    }
    path.strip_prefix("/shorts/")
        .or_else(|| path.strip_prefix("/embed/"))
}

impl Link {
    pub fn parse(raw: &str) -> Result<Self> {
        let raw = raw.trim();
        ensure!(
            raw.len() <= 8192 && !raw.chars().any(char::is_control),
            "Cole um único link de áudio ou vídeo."
        );
        let mut url = Url::parse(raw).ok().context("Cole um link HTTPS válido.")?;
        ensure!(
            url.scheme() == "https"
                && url.host().is_some()
                && url.port().is_none()
                && url.username().is_empty()
                && url.password().is_none(),
            "Use um link HTTPS sem usuário, senha ou porta alternativa."
        );
        url.set_fragment(None);
        let host = url.host_str().unwrap().trim_end_matches('.');
        if !matches!(
            host,
            "youtu.be" | "youtube.com" | "www.youtube.com" | "m.youtube.com" | "music.youtube.com"
        ) {
            return Ok(Self(Kind::Direct(url)));
        }
        let id = if host != "youtu.be" && url.path() == "/watch" {
            let mut videos = url
                .query_pairs()
                .filter_map(|(key, value)| (key == "v").then_some(value));
            let first = videos.next();
            ensure!(
                videos.next().is_none(),
                "Cole o link de um único vídeo do YouTube."
            );
            first.map(|value| value.into_owned())
        } else {
            youtube_id(&url).map(str::to_owned)
        };
        let id = id
            .filter(|id| {
                id.len() == 11
                    && id
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
            })
            .context(
                "Cole o link de um vídeo do YouTube. Lives e playlists ficam fora desta versão.",
            )?;
        Ok(Self(Kind::Youtube(id)))
    }

    pub fn download(
        &self,
        dir: &Path,
        cancelled: &AtomicBool,
        progress: &mut dyn FnMut(Option<f32>),
    ) -> Result<(PathBuf, String)> {
        ensure!(!cancelled.load(Ordering::Acquire), "Transcrição cancelada.");
        let (media, title) = match &self.0 {
            Kind::Direct(url) => direct::download(url, dir, cancelled, progress)?,
            Kind::Youtube(id) => youtube::download(id, dir, cancelled, progress)?,
        };
        ensure!(!cancelled.load(Ordering::Acquire), "Transcrição cancelada.");
        Ok((media, title))
    }
}

#[cfg(test)]
mod tests;
