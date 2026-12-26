//! Resolve a single public GitHub release file without enumerating repository history.
use super::*;

fn parse(input: &str) -> Result<(String, String, String)> {
    let path = input
        .strip_prefix("https://github.com/")
        .context("Expected a public GitHub release URL")?;
    ensure!(
        !path.contains(['?', '#', '\\']) && !path.chars().any(char::is_control),
        "Use a permanent GitHub asset link without a query"
    );
    let (repo, asset) = path
        .split_once("/releases/download/")
        .context("Missing release path")?;
    ensure!(repository(repo)? == repo, "Invalid repository name");
    let (tag, file) = asset.rsplit_once('/').context("Missing filename")?;
    let decode = |s: &str| -> Result<String> {
        // Decode a URL path component without treating a literal plus as a space.
        let mut url = Url::parse("https://github.com")?;
        url.set_query(Some(&format!(
            "v={}",
            s.replace('+', "%2B").replace('&', "%26")
        )));
        let text = url
            .query_pairs()
            .next()
            .context("Empty component")?
            .1
            .into_owned();
        ensure!(
            !text.contains(['\u{fffd}', '\\']) && !text.chars().any(char::is_control),
            "Invalid URL component"
        );
        Ok(text)
    };
    let name = decode(file)?;
    let tag = decode(tag)?;
    ensure!(
        tag.split('/').all(|p| !matches!(p, "" | "." | ".."))
            && !name.is_empty()
            && safe(&name) == name,
        "Unsafe tag or filename"
    );
    Ok((repo.into(), tag, name))
}

pub(super) async fn inspect_asset(input: &str, dir: &str) -> Result<Project> {
    let (repo, tag, name) = parse(input)?;
    let response = client()?
        .head(input)
        .send()
        .await
        .map_err(|e| e.without_url())?;
    ensure!(
        response.status() == 200,
        "GitHub {} · Check the public asset link",
        response.status()
    );
    let size = response
        .headers()
        .get(reqwest::header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok()?.parse::<u64>().ok())
        .filter(|v| *v > 0)
        .context("GitHub did not provide an asset size")?;
    Ok(Project {
        repo,
        home: String::new(),
        branch: String::new(),
        releases: vec![Release {
            direct: true,
            tag,
            date: String::new(),
            latest: false,
            pre: false,
            body: "Direct asset link. Release metadata and publisher digest were not requested."
                .into(),
            files: vec![Asset {
                name,
                size,
                url: input.into(),
                digest: String::new(),
                source: false,
                selected: true,
            }],
        }],
        free: fs2::available_space(dir)?,
        existing: fs::read_dir(dir)?
            .filter_map(|e| e.ok().map(|v| v.file_name().to_string_lossy().into_owned()))
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn permanent_links_only() -> Result<()> {
        let base = "https://github.com/org/repo/releases/download/";
        assert_eq!(
            parse(&format!("{base}a%2Fb/test+x%20y.zip"))?,
            ("org/repo".into(), "a/b".into(), "test+x y.zip".into())
        );
        for bad in [
            "v1/%2e%2e%2ftest",
            "v1/a.zip?secret=value",
            "v1/CON",
            "v1/test%5cfile",
            "v1/",
            "../test.bin",
        ] {
            assert!(parse(&format!("{base}{bad}")).is_err(), "{bad}");
        }
        assert!(parse("https://github.com.example/org/repo/releases/download/x/y").is_err());
        Ok(())
    }
}
