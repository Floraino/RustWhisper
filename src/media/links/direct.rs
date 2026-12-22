use super::MAX_BYTES;
use anyhow::{Context, Result, ensure};
use std::{
    fs::OpenOptions,
    io::{Read, Write},
    net::IpAddr,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use ureq::{
    Agent,
    config::Config,
    http::{HeaderMap, Uri},
    unversioned::{
        resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver},
        transport::{DefaultConnector, NextTimeout},
    },
};
use url::{Host, Url};

const MAX_REDIRECTS: usize = 3;
const NETWORK_ERROR: &str = "Não consegui baixar a mídia. Confira o endereço e a conexão.";
const TOO_LARGE: &str = "O download ultrapassa o limite de 500 MB.";
const BAD_MEDIA: &str = "O endereço precisa apontar diretamente para um arquivo de áudio ou vídeo.";

pub(super) fn download(
    url: &Url,
    dir: &Path,
    cancelled: &AtomicBool,
    progress: &mut dyn FnMut(Option<f32>),
) -> Result<(PathBuf, String)> {
    let config = Config::builder()
        .https_only(true)
        .proxy(None)
        .max_redirects(0)
        .max_response_header_size(16 * 1024)
        .http_status_as_error(false)
        .timeout_resolve(Some(Duration::from_secs(4)))
        .timeout_connect(Some(Duration::from_secs(5)))
        .timeout_recv_response(Some(Duration::from_secs(8)))
        .timeout_per_read(Some(Duration::from_secs(8)))
        .timeout_global(Some(Duration::from_secs(1800)))
        .build();
    let agent = Agent::with_parts(config, DefaultConnector::default(), PublicResolver);
    let title = note_title(url);
    let mut current = url.clone();
    for redirects in 0..=MAX_REDIRECTS {
        check_cancel(cancelled)?;
        check_url(&current)?;
        current.set_fragment(None);
        let response = agent
            .get(current.as_str())
            .header("accept-encoding", "identity")
            .call();
        check_cancel(cancelled)?;
        let mut response = response.map_err(|_| anyhow::anyhow!(NETWORK_ERROR))?;
        if matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
            ensure!(
                redirects < MAX_REDIRECTS,
                "O endereço redirecionou vezes demais."
            );
            let location = header(response.headers(), "location")?.context(NETWORK_ERROR)?;
            current = redirect(&current, location)?;
            continue;
        }
        ensure!(response.status().as_u16() == 200, NETWORK_ERROR);
        let headers = response.headers();
        ensure!(
            header(headers, "content-encoding")?.is_none_or(|v| v.eq_ignore_ascii_case("identity")),
            "O site enviou a mídia em um formato de transporte incompatível."
        );
        let expected = header(headers, "content-length")?
            .map(|value| {
                value
                    .parse::<u64>()
                    .map_err(|_| anyhow::anyhow!(NETWORK_ERROR))
            })
            .transpose()?;
        ensure!(expected.is_none_or(|len| len <= MAX_BYTES), TOO_LARGE);
        let ext = media_extension(header(headers, "content-type")?, &current)?;
        let path = dir.join(format!("midia.{ext}"));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|_| anyhow::anyhow!("Não consegui preparar o arquivo temporário."))?;
        copy_body(
            response.body_mut().as_reader(),
            &mut file,
            MAX_BYTES,
            expected,
            cancelled,
            progress,
        )?;
        file.flush()
            .map_err(|_| anyhow::anyhow!("Não consegui concluir o arquivo temporário."))?;
        return Ok((path, title));
    }
    anyhow::bail!(NETWORK_ERROR)
}

fn header<'a>(headers: &'a HeaderMap, name: &'static str) -> Result<Option<&'a str>> {
    let mut values = headers.get_all(name).into_iter();
    let value = values
        .next()
        .map(|value| value.to_str().map_err(|_| anyhow::anyhow!(NETWORK_ERROR)))
        .transpose()?;
    ensure!(values.next().is_none(), NETWORK_ERROR);
    Ok(value)
}

fn check_url(url: &Url) -> Result<()> {
    ensure!(
        url.scheme() == "https"
            && url.port().is_none()
            && url.username().is_empty()
            && url.password().is_none()
            && url.as_str().len() <= 8192,
        "Use um endereço HTTPS na porta padrão, sem login ou senha."
    );
    let public = match url.host() {
        Some(Host::Domain(domain)) => {
            let domain = domain.trim_end_matches('.');
            domain.contains('.') && !domain.ends_with(".localhost") && !domain.ends_with(".local")
        }
        Some(Host::Ipv4(ip)) => public_ip(ip.into()),
        Some(Host::Ipv6(ip)) => public_ip(ip.into()),
        None => false,
    };
    ensure!(public, "Use um endereço público de áudio ou vídeo.");
    Ok(())
}

fn redirect(url: &Url, location: &str) -> Result<Url> {
    let next = url
        .join(location)
        .map_err(|_| anyhow::anyhow!(NETWORK_ERROR))?;
    check_url(&next)?;
    Ok(next)
}

fn public_ip(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(ip) => !matches!(
            ip.octets(),
            [0 | 10 | 127 | 224..=255, ..]
                | [100, 64..=127, ..]
                | [169, 254, ..]
                | [172, 16..=31, ..]
                | [192, 0, 0 | 2, _]
                | [192, 88, 99, _]
                | [192, 168, ..]
                | [198, 18 | 19, ..]
                | [198, 51, 100, _]
                | [203, 0, 113, _]
        ),
        IpAddr::V6(ip) => {
            matches!(ip.segments()[0], 0x2000..=0x3fff)
                && !matches!(
                    ip.segments(),
                    [0x2001, 0..=0x01ff | 0x0db8, ..] | [0x2002, ..] | [0x3fff, ..]
                )
        }
    }
}

#[derive(Debug)]
struct PublicResolver;

impl Resolver for PublicResolver {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let addrs = DefaultResolver::default().resolve(uri, config, timeout)?;
        // A conexão usa os endereços aprovados aqui, sem uma segunda resolução.
        if addrs.iter().all(|address| public_ip(address.ip())) {
            Ok(addrs)
        } else {
            Err(ureq::Error::HostNotFound)
        }
    }
}

fn media_extension(content_type: Option<&str>, url: &Url) -> Result<&'static str> {
    let ext = url.path().rsplit_once('.').map(|(_, ext)| ext);
    let hint = [
        "wav", "mp3", "m4a", "ogg", "opus", "mp4", "mov", "webm", "flac",
    ]
    .into_iter()
    .find(|extension| ext.is_some_and(|value| value.eq_ignore_ascii_case(extension)));
    let mime = content_type
        .unwrap_or("application/octet-stream")
        .split(';')
        .next()
        .unwrap_or_default();
    let mime = mime.trim().to_ascii_lowercase();
    match mime.as_str() {
        "audio/wav" | "audio/x-wav" | "audio/wave" => Ok("wav"),
        "audio/mpeg" | "audio/mp3" => Ok("mp3"),
        "application/ogg" | "audio/ogg" | "audio/opus" => Ok("ogg"),
        "audio/mp4" | "audio/x-m4a" => Ok("m4a"),
        "video/mp4" => Ok("mp4"),
        "video/quicktime" => Ok("mov"),
        "video/webm" | "audio/webm" => Ok("webm"),
        "audio/flac" | "audio/x-flac" => Ok("flac"),
        "application/octet-stream" => hint.context(BAD_MEDIA),
        mime if mime.starts_with("audio/") || mime.starts_with("video/") => {
            Ok(hint.unwrap_or("media"))
        }
        _ => anyhow::bail!(BAD_MEDIA),
    }
}

fn note_title(url: &Url) -> String {
    let host: String = url
        .host_str()
        .unwrap_or_default()
        .chars()
        .take(100)
        .collect();
    format!("Transcrição de {host}")
}

fn check_cancel(cancelled: &AtomicBool) -> Result<()> {
    ensure!(!cancelled.load(Ordering::Acquire), "Transcrição cancelada.");
    Ok(())
}

fn copy_body(
    mut input: impl Read,
    mut output: impl Write,
    limit: u64,
    expected: Option<u64>,
    cancelled: &AtomicBool,
    progress: &mut dyn FnMut(Option<f32>),
) -> Result<()> {
    let mut buffer = [0; 64 * 1024];
    let mut written = 0_u64;
    let mut percent = 0;
    progress(expected.map(|_| 0.0));
    loop {
        check_cancel(cancelled)?;
        let room = (limit - written).saturating_add(1).min(buffer.len() as u64) as usize;
        let count = input.read(&mut buffer[..room]);
        check_cancel(cancelled)?;
        let count = count.map_err(|_| anyhow::anyhow!(NETWORK_ERROR))?;
        if count == 0 {
            break;
        }
        written += count as u64;
        ensure!(written <= limit, TOO_LARGE);
        ensure!(expected.is_none_or(|size| written <= size), NETWORK_ERROR);
        output
            .write_all(&buffer[..count])
            .map_err(|_| anyhow::anyhow!("Não consegui gravar o arquivo temporário."))?;
        if let Some(size) = expected {
            let next = written.saturating_mul(100) / size;
            if next > percent {
                percent = next;
                progress(Some((written as f64 / size as f64) as f32));
            }
        }
    }
    ensure!(
        written > 0 && expected.is_none_or(|size| written == size),
        NETWORK_ERROR
    );
    Ok(())
}

#[cfg(test)]
mod tests;
