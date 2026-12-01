// Reconocer enlaces de vídeo en texto copiado (igual que util/Enlaces.kt de Android)

const DOMINIOS_SOPORTADOS: [&str; 13] = [
    "youtube.com", "youtu.be", "tiktok.com", "x.com", "twitter.com", "instagram.com",
    "facebook.com", "fb.watch", "fb.com", "open.spotify.com", "spotify.link", "linkedin.com", "lnkd.in",
];

/// Las apps suelen copiar "Mira este vídeo https://...": se queda solo la URL
pub fn extraer_url(texto: &str) -> Option<String> {
    let minusculas = texto.to_ascii_lowercase();
    let inicio = ["https://", "http://"].iter().filter_map(|p| minusculas.find(p)).min()?;
    let url: String = texto[inicio..]
        .chars()
        .take_while(|c| !c.is_whitespace() && !matches!(c, '<' | '>' | '"' | '\''))
        .collect();
    let url = url.trim_end_matches(['.', ',', ')', ']']).to_string();
    host(&url).map(|_| url)
}

/// ¿Es de una de las plataformas conocidas?
pub fn es_soportada(url: &str) -> bool {
    host(url).is_some_and(|h| DOMINIOS_SOPORTADOS.iter().any(|d| h == *d || h.ends_with(&format!(".{d}"))))
}

/// ¿Es de LinkedIn (linkedin.com o su acortador lnkd.in, que yt-dlp sigue solo)?
pub fn es_de_linkedin(url: &str) -> bool {
    host(url).is_some_and(|h| ["linkedin.com", "lnkd.in"].iter().any(|d| h == *d || h.ends_with(&format!(".{d}"))))
}

/// ¿Es un enlace que es solo de una lista de YouTube (youtube.com/playlist?list=…)? Un vídeo
/// abierto dentro de una lista (watch?v=…&list=…) no lo es: se baja solo ese vídeo.
pub fn es_solo_lista(url: &str) -> bool {
    let Some(h) = host(url) else { return false };
    if !(h == "youtube.com" || h.ends_with(".youtube.com")) {
        return false;
    }
    let resto = url.trim().split_once("://").map_or("", |(_, r)| r);
    let ruta_y_consulta = resto.split_once('/').map_or("", |(_, r)| r);
    let (ruta, consulta) = ruta_y_consulta.split_once('?').unwrap_or((ruta_y_consulta, ""));
    let ruta = ruta.trim_end_matches('/');
    (ruta.eq_ignore_ascii_case("playlist") && consulta.split('&').any(|p| p.starts_with("list=") && p.len() > 5))
        || ruta.to_ascii_lowercase().starts_with("browse/mpreb_")
}

/// Dominio de una URL en minúsculas, sin usuario ni puerto
pub fn host(url: &str) -> Option<String> {
    let resto = url.trim().split_once("://")?.1;
    let autoridad = resto.split(['/', '?', '#']).next()?;
    let sin_usuario = autoridad.rsplit('@').next()?;
    let sin_puerto = sin_usuario.split(':').next()?;
    (!sin_puerto.is_empty()).then(|| sin_puerto.to_lowercase())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn linkedin() {
        assert!(es_soportada("https://lnkd.in/p/abcd1234"));
        assert!(es_soportada("https://www.linkedin.com/posts/alguien_algo-ugcPost-123-Ab/"));
        assert!(es_de_linkedin("https://es.linkedin.com/feed/update/urn:li:activity:123/"));
        assert!(es_de_linkedin("https://lnkd.in/p/abcd1234"));
        assert!(!es_de_linkedin("https://linkedin.com.ejemplo.com/posts/x"));
        assert!(!es_de_linkedin("https://youtu.be/abc"));
    }

    #[test]
    fn extrae_la_url_de_un_texto() {
        assert_eq!(
            extraer_url("Mira este vídeo https://youtu.be/abc.").as_deref(),
            Some("https://youtu.be/abc")
        );
        assert_eq!(
            extraer_url("(HTTPS://www.TikTok.com/@a/video/1)").as_deref(),
            Some("HTTPS://www.TikTok.com/@a/video/1")
        );
        assert_eq!(extraer_url("sin enlace"), None);
        assert_eq!(extraer_url("https://"), None);
    }

    #[test]
    fn enlaces_que_son_solo_de_lista() {
        assert!(es_solo_lista("https://www.youtube.com/playlist?list=PL123"));
        assert!(es_solo_lista("https://music.youtube.com/playlist?list=OLAK5uy_x&si=a"));
        assert!(!es_solo_lista("https://www.youtube.com/watch?v=abc&list=PL123"));
        assert!(!es_solo_lista("https://youtu.be/abc?list=PL123"));
        assert!(!es_solo_lista("https://www.youtube.com/playlist"));
        assert!(!es_solo_lista("https://ejemplo.com/playlist?list=PL123"));
        assert!(es_solo_lista("https://music.youtube.com/browse/MPREb_7ltM34kr0mH"));
    }

    #[test]
    fn plataformas_soportadas() {
        assert!(es_soportada("https://www.youtube.com/watch?v=1"));
        assert!(es_soportada("https://m.facebook.com/x"));
        assert!(es_soportada("https://fb.watch/abc"));
        assert!(!es_soportada("https://ejemplo.com/youtube.com"));
        assert!(!es_soportada("https://notx.com/a"));
        assert_eq!(host("HTTPS://user@Www.X.com:443/a"), Some("www.x.com".into()));
    }
}
