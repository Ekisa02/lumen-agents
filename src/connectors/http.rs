use anyhow::Result;

pub async fn get_json(url: &str) -> Result<String> {
    let res = reqwest::get(url).await?;
    let text = res.text().await?;
    Ok(text)
}
