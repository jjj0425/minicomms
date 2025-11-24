use aho_corasick::AhoCorasick;
use regex::Regex;
use tonic::{transport::Server, Request, Response, Status};
use tracing_subscriber::{fmt, EnvFilter};

pub mod pb {
    include!(concat!(env!("OUT_DIR"), "/moderation.rs"));
}
use pb::{
    moderation_server::{Moderation, ModerationServer},
    CheckRequest, CheckResponse, Reason,
};

struct ModSvc {
    ac: AhoCorasick,
    blocked_words: Vec<String>,
    re_email: Regex,
    re_phone: Regex,
}

#[tonic::async_trait]
impl Moderation for ModSvc {
    async fn check(&self, req: Request<CheckRequest>) -> Result<Response<CheckResponse>, Status> {
        let text = req.into_inner().text;
        let mut reasons = Vec::new();

        // 1️⃣ 敏感詞偵測
        if let Some(mat) = self.ac.find(text.as_bytes()) {
            let idx = mat.pattern();
            let word = &self.blocked_words[idx];
            reasons.push(Reason {
                rule: "blocked_word".into(),
                detail: word.clone(),
            });
        }

        // 2️⃣ Email 偵測
        if self.re_email.is_match(&text) {
            reasons.push(Reason {
                rule: "pii_email".into(),
                detail: "contains email".into(),
            });
        }

        // 3️⃣ Phone 偵測
        if self.re_phone.is_match(&text) {
            reasons.push(Reason {
                rule: "pii_phone".into(),
                detail: "contains phone".into(),
            });
        }

        Ok(Response::new(CheckResponse {
            approved: reasons.is_empty(),
            reasons,
        }))
    }
}

#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    fmt().with_env_filter(EnvFilter::from_default_env()).init();

    // 初始化敏感詞
    let blocked_words = vec!["password", "secret", "classified"]
        .into_iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    let ac = AhoCorasick::new(&blocked_words).unwrap();

    let re_email = Regex::new(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}").unwrap();
    let re_phone = Regex::new(r"\b\d{3}[- ]?\d{3}[- ]?\d{4}\b").unwrap();

    let svc = ModSvc {
        ac,
        blocked_words,
        re_email,
        re_phone,
    };

    let addr = "0.0.0.0:50051".parse()?;
    println!("moderation listening on {}", addr);

    Server::builder()
        .add_service(ModerationServer::new(svc))
        .serve(addr)
        .await?;
    Ok(())
}
