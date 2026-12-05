//! 传输实现（可选 reqwest；其他平台自行实现 Transport trait）
#[cfg(feature = "reqwest-impl")]
pub mod reqwest_impl {
    use kg_core::request::{HttpResponse, Transport};
    use kg_core::KgError;
    use std::collections::BTreeMap;

    pub struct ReqwestTransport;

    impl Transport for ReqwestTransport {
        fn send(
            &self,
            method: &str,
            url: &str,
            headers: &BTreeMap<String, String>,
            query: &BTreeMap<String, String>,
            body: Option<&[u8]>,
        ) -> Result<HttpResponse, KgError> {
            let client = reqwest::blocking::Client::builder()
                .danger_accept_invalid_certs(false)
                .build()
                .map_err(|e| KgError::transport(e.to_string()))?;
            let qs: Vec<String> = query
                .iter()
                .map(|(k, v)| format!("{k}={}", urlencode(v)))
                .collect();
            let full = if qs.is_empty() {
                url.to_string()
            } else {
                format!("{url}?{}", qs.join("&"))
            };
            let mut req = match method.to_uppercase().as_str() {
                "POST" => client.post(&full),
                "GET" => client.get(&full),
                m => client.request(
                    reqwest::Method::from_bytes(m.as_bytes())
                        .map_err(|e| KgError::transport(e.to_string()))?,
                    &full,
                ),
            };
            for (k, v) in headers {
                req = req.header(k, v);
            }
            if let Some(b) = body {
                req = req.body(b.to_vec());
            }
            let resp = req.send().map_err(|e| KgError::network(e.to_string()))?;
            let status = resp.status().as_u16();
            let mut hd = BTreeMap::new();
            for (k, v) in resp.headers().iter() {
                hd.insert(k.to_string(), v.to_str().unwrap_or_default().to_string());
            }
            let body_bytes = resp
                .bytes()
                .map_err(|e| KgError::network(e.to_string()))?
                .to_vec();
            Ok(HttpResponse {
                status,
                headers: hd,
                body: body_bytes,
            })
        }
    }

    fn urlencode(s: &str) -> String {
        let mut out = String::new();
        for b in s.bytes() {
            let c = b as char;
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' || c == '~' {
                out.push(c);
            } else {
                out.push_str(&format!("%{b:02X}"));
            }
        }
        out
    }
}
