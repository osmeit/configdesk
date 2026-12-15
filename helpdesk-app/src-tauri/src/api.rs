use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const ONLINE_THRESHOLD_SECS: i64 = 90;
const PAGE_SIZE: usize = 200;

fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    let opt = Option::deserialize(deserializer)?;
    Ok(opt.unwrap_or_default())
}

#[derive(Debug, Deserialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
struct ApiEnvelope<T> {
    #[serde(default)]
    code: i64,
    #[serde(default)]
    msg: Option<String>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    data: Option<T>,
}

#[derive(Debug, Deserialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
struct PagedList<T> {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    list: Vec<T>,
    #[serde(default)]
    total: usize,
}

#[derive(Debug, Deserialize)]
struct LoginData {
    #[serde(default)]
    token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrentUser {
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub nickname: String,
    #[serde(default)]
    pub email: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub route_names: Vec<String>,
    #[serde(default)]
    pub is_admin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawPeer {
    #[serde(default)]
    pub row_id: i64,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub cpu: String,
    #[serde(default)]
    pub hostname: String,
    #[serde(default)]
    pub memory: String,
    #[serde(default)]
    pub os: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub uuid: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub user_id: i64,
    #[serde(default)]
    pub last_online_time: Option<i64>,
    #[serde(default)]
    pub last_online_ip: String,
    #[serde(default)]
    pub group_id: i64,
    #[serde(default)]
    pub alias: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PeerItem {
    pub row_id: i64,
    pub id: String,
    pub hostname: String,
    pub alias: String,
    pub username: String,
    pub os: String,
    pub cpu: String,
    pub memory: String,
    pub version: String,
    pub last_online_time: i64,
    pub last_online_ip: String,
    pub uuid: String,
    pub group_id: i64,
    pub online: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddressBookItem {
    #[serde(default)]
    pub row_id: i64,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub hostname: String,
    #[serde(default)]
    pub alias: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub tags: Vec<String>,
    #[serde(default)]
    pub hash: String,
    #[serde(default)]
    pub user_id: i64,
    #[serde(default, rename = "forceAlwaysRelay")]
    pub force_always_relay: bool,
    #[serde(default, rename = "rdpPort")]
    pub rdp_port: String,
    #[serde(default, rename = "rdpUsername")]
    pub rdp_username: String,
    #[serde(default)]
    pub online: bool,
    #[serde(default)]
    pub collection_id: i64,
    #[serde(default, rename = "loginName")]
    pub login_name: String,
    #[serde(default, rename = "sameServer")]
    pub same_server: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionItem {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagItem {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddressBookForm {
    #[serde(default)]
    pub row_id: Option<i64>,
    pub id: String,
    #[serde(default)]
    pub alias: String,
    #[serde(default)]
    pub hostname: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub tags: Vec<String>,
    #[serde(default)]
    pub collection_id: i64,
    #[serde(default)]
    pub user_id: i64,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub hash: String,
    #[serde(default, rename = "forceAlwaysRelay")]
    pub force_always_relay: bool,
    #[serde(default, rename = "rdpPort")]
    pub rdp_port: String,
    #[serde(default, rename = "rdpUsername")]
    pub rdp_username: String,
    #[serde(default)]
    pub online: bool,
    #[serde(default, rename = "loginName")]
    pub login_name: String,
    #[serde(default, rename = "sameServer")]
    pub same_server: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DashboardPayload {
    pub user: CurrentUser,
    pub peers: Vec<PeerItem>,
    pub address_book: Vec<AddressBookItem>,
    pub collections: Vec<CollectionItem>,
    pub tags: Vec<TagItem>,
    pub server_time: i64,
}

pub fn normalize_server_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err("Adres serwera nie może być pusty.".to_string());
    }
    if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
        Ok(trimmed.to_string())
    } else {
        Ok(format!("https://{trimmed}"))
    }
}

pub fn is_peer_online(last_online_time: Option<i64>, now_unix: i64) -> bool {
    let Some(ts) = last_online_time else {
        return false;
    };
    if ts <= 0 {
        return false;
    }
    now_unix.saturating_sub(ts) <= ONLINE_THRESHOLD_SECS
}

fn now_unix_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn build_client() -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| format!("Błąd inicjalizacji klienta HTTP: {e}"))
}

fn extract_error_msg<T>(env: &ApiEnvelope<T>, fallback: &str) -> String {
    env.msg
        .as_deref()
        .or(env.message.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback)
        .to_string()
}

pub async fn login(server_url: &str, username: &str, password: &str) -> Result<String, String> {
    let base = normalize_server_url(server_url)?;
    let client = build_client()?;
    let url = format!("{base}/api/admin/login");

    let resp = client
        .post(&url)
        .json(&json!({
            "username": username.trim(),
            "password": password,
        }))
        .send()
        .await
        .map_err(|e| format!("Nie udało się połączyć z serwerem {base}: {e}"))?;

    let status = resp.status();
    let text = resp
        .text()
        .await
        .map_err(|e| format!("Błąd odczytu odpowiedzi serwera: {e}"))?;
    let env: ApiEnvelope<LoginData> = serde_json::from_str(&text)
        .map_err(|e| format!("Nieprawidłowa odpowiedź serwera (HTTP {status}): {e}"))?;

    if !status.is_success() || env.code != 0 {
        return Err(extract_error_msg(&env, "Nieprawidłowy login lub hasło."));
    }

    let token = env
        .data
        .map(|d| d.token)
        .unwrap_or_default()
        .trim()
        .to_string();
    if token.is_empty() {
        return Err("Serwer nie zwrócił tokena sesji.".to_string());
    }
    Ok(token)
}

pub async fn logout(server_url: &str, token: &str) {
    let Ok(base) = normalize_server_url(server_url) else {
        return;
    };
    let Ok(client) = build_client() else {
        return;
    };
    let _ = client
        .post(format!("{base}/api/admin/logout"))
        .header("api-token", token)
        .send()
        .await;
}

async fn get_envelope<T: for<'de> Deserialize<'de>>(
    client: &Client,
    url: &str,
    token: &str,
) -> Result<(u16, ApiEnvelope<T>), String> {
    let resp = client
        .get(url)
        .header("api-token", token)
        .send()
        .await
        .map_err(|e| format!("Błąd połączenia z API: {e}"))?;
    let status = resp.status().as_u16();
    let text = resp
        .text()
        .await
        .map_err(|e| format!("Błąd odczytu odpowiedzi API: {e}"))?;
    let env: ApiEnvelope<T> = serde_json::from_str(&text)
        .map_err(|e| format!("Nieprawidłowy format odpowiedzi API (HTTP {status}): {e}"))?;
    Ok((status, env))
}

async fn post_json(
    client: &Client,
    url: &str,
    token: &str,
    body: Value,
) -> Result<(), String> {
    let resp = client
        .post(url)
        .header("api-token", token)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Błąd połączenia z API: {e}"))?;
    let status = resp.status();
    let text = resp
        .text()
        .await
        .map_err(|e| format!("Błąd odczytu odpowiedzi API: {e}"))?;
    let env: ApiEnvelope<Value> = serde_json::from_str(&text)
        .map_err(|e| format!("Nieprawidłowy format odpowiedzi API (HTTP {status}): {e}"))?;
    if !status.is_success() || env.code != 0 {
        return Err(extract_error_msg(&env, "Operacja nie powiodła się."));
    }
    Ok(())
}

pub async fn fetch_current_user(
    client: &Client,
    base: &str,
    token: &str,
) -> Result<CurrentUser, String> {
    let (status, env) = get_envelope::<CurrentUser>(
        client,
        &format!("{base}/api/admin/user/current"),
        token,
    )
    .await?;
    if status == 401 || status == 403 || env.code != 0 {
        return Err("Sesja wygasła. Zaloguj się ponownie.".to_string());
    }
    let mut user = env
        .data
        .ok_or_else(|| "Brak danych użytkownika w odpowiedzi serwera.".to_string())?;
    user.is_admin = user
        .route_names
        .iter()
        .any(|r| r == "*" || r.eq_ignore_ascii_case("PeerList") || r.eq_ignore_ascii_case("Admin"));
    Ok(user)
}

async fn fetch_paged<T: for<'de> Deserialize<'de>>(
    client: &Client,
    base: &str,
    path: &str,
    token: &str,
) -> Result<Vec<T>, String> {
    let mut all = Vec::new();
    let mut page = 1usize;
    loop {
        let sep = if path.contains('?') { '&' } else { '?' };
        let url = format!("{base}{path}{sep}page={page}&page_size={PAGE_SIZE}");
        let (status, env) = get_envelope::<PagedList<T>>(client, &url, token).await?;
        if status == 401 || status == 403 {
            return Err(format!("Brak uprawnień lub sesja wygasła (HTTP {status})."));
        }
        if env.code != 0 {
            return Err(extract_error_msg(&env, "Błąd pobierania danych z serwera."));
        }
        let paged = match env.data {
            Some(d) => d,
            None => break,
        };
        let fetched = paged.list.len();
        all.extend(paged.list);
        if fetched < PAGE_SIZE || all.len() >= paged.total {
            break;
        }
        page += 1;
        if page > 50 {
            break;
        }
    }
    Ok(all)
}

pub async fn fetch_dashboard(server_url: &str, token: &str) -> Result<DashboardPayload, String> {
    let base = normalize_server_url(server_url)?;
    let client = build_client()?;
    let mut user = fetch_current_user(&client, &base, token).await?;

    let (raw_peers, use_admin_routes) = if user.is_admin {
        match fetch_paged::<RawPeer>(&client, &base, "/api/admin/peer/list", token).await {
            Ok(list) => (list, true),
            Err(_) => {
                user.is_admin = false;
                (
                    fetch_paged::<RawPeer>(&client, &base, "/api/admin/my/peer/list", token)
                        .await?,
                    false,
                )
            }
        }
    } else {
        match fetch_paged::<RawPeer>(&client, &base, "/api/admin/peer/list", token).await {
            Ok(list) => {
                user.is_admin = true;
                (list, true)
            }
            Err(_) => (
                fetch_paged::<RawPeer>(&client, &base, "/api/admin/my/peer/list", token).await?,
                false,
            ),
        }
    };

    let now = now_unix_secs();
    let peers: Vec<PeerItem> = raw_peers
        .into_iter()
        .map(|p| {
            let online = is_peer_online(p.last_online_time, now);
            PeerItem {
                row_id: p.row_id,
                id: p.id,
                hostname: p.hostname,
                alias: p.alias,
                username: p.username,
                os: p.os,
                cpu: p.cpu,
                memory: p.memory,
                version: p.version,
                last_online_time: p.last_online_time.unwrap_or(0),
                last_online_ip: p.last_online_ip,
                uuid: p.uuid,
                group_id: p.group_id,
                online,
            }
        })
        .collect();

    let ab_path = if use_admin_routes {
        "/api/admin/address_book/list"
    } else {
        "/api/admin/my/address_book/list"
    };
    let col_path = if use_admin_routes {
        "/api/admin/address_book_collection/list"
    } else {
        "/api/admin/my/address_book_collection/list"
    };
    let tag_path = if use_admin_routes {
        "/api/admin/tag/list"
    } else {
        "/api/admin/my/tag/list"
    };

    let address_book = fetch_paged::<AddressBookItem>(&client, &base, ab_path, token).await?;
    let collections = fetch_paged::<CollectionItem>(&client, &base, col_path, token)
        .await
        .unwrap_or_default();
    let tags = fetch_paged::<TagItem>(&client, &base, tag_path, token)
        .await
        .unwrap_or_default();

    Ok(DashboardPayload {
        user,
        peers,
        address_book,
        collections,
        tags,
        server_time: now,
    })
}

fn create_address_book_path(is_admin: bool, user_id: i64) -> &'static str {
    if is_admin && user_id > 0 {
        "/api/admin/address_book/create"
    } else {
        "/api/admin/my/address_book/create"
    }
}

pub async fn create_address_book(
    server_url: &str,
    token: &str,
    is_admin: bool,
    form: AddressBookForm,
) -> Result<(), String> {
    let base = normalize_server_url(server_url)?;
    let client = build_client()?;
    let path = create_address_book_path(is_admin, form.user_id);
    post_json(
        &client,
        &format!("{base}{path}"),
        token,
        json!({
            "id": form.id.trim(),
            "alias": form.alias.trim(),
            "hostname": form.hostname.trim(),
            "username": form.username.trim(),
            "platform": form.platform.trim(),
            "tags": form.tags,
            "collection_id": form.collection_id,
            "user_id": form.user_id,
        }),
    )
    .await
}

pub async fn update_address_book(
    server_url: &str,
    token: &str,
    is_admin: bool,
    form: AddressBookForm,
) -> Result<(), String> {
    let base = normalize_server_url(server_url)?;
    let client = build_client()?;
    let path = if is_admin {
        "/api/admin/address_book/update"
    } else {
        "/api/admin/my/address_book/update"
    };
    let row_id = form
        .row_id
        .ok_or_else(|| "Brak row_id dla wpisu książki adresowej.".to_string())?;
    post_json(
        &client,
        &format!("{base}{path}"),
        token,
        json!({
            "row_id": row_id,
            "id": form.id.trim(),
            "alias": form.alias.trim(),
            "hostname": form.hostname.trim(),
            "username": form.username.trim(),
            "platform": form.platform.trim(),
            "tags": form.tags,
            "collection_id": form.collection_id,
            "user_id": form.user_id,
            "password": form.password,
            "hash": form.hash,
            "forceAlwaysRelay": form.force_always_relay,
            "rdpPort": form.rdp_port,
            "rdpUsername": form.rdp_username,
            "online": form.online,
            "loginName": form.login_name,
            "sameServer": form.same_server,
        }),
    )
    .await
}

pub async fn delete_address_book(
    server_url: &str,
    token: &str,
    is_admin: bool,
    row_id: i64,
    peer_id: &str,
) -> Result<(), String> {
    let base = normalize_server_url(server_url)?;
    let client = build_client()?;
    let path = if is_admin {
        "/api/admin/address_book/delete"
    } else {
        "/api/admin/my/address_book/delete"
    };
    post_json(
        &client,
        &format!("{base}{path}"),
        token,
        json!({
            "row_id": row_id,
            "id": peer_id.trim(),
        }),
    )
    .await
}

pub async fn update_peer_alias(
    server_url: &str,
    token: &str,
    peer: PeerItem,
    alias: &str,
) -> Result<(), String> {
    let base = normalize_server_url(server_url)?;
    let client = build_client()?;
    post_json(
        &client,
        &format!("{base}/api/admin/peer/update"),
        token,
        json!({
            "row_id": peer.row_id,
            "id": peer.id,
            "alias": alias.trim(),
            "hostname": peer.hostname,
            "username": peer.username,
            "os": peer.os,
            "cpu": peer.cpu,
            "memory": peer.memory,
            "uuid": peer.uuid,
            "version": peer.version,
            "group_id": peer.group_id,
        }),
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_server_url() {
        assert_eq!(
            normalize_server_url("https://desk.itcr.pl/").unwrap(),
            "https://desk.itcr.pl"
        );
        assert_eq!(
            normalize_server_url("desk.itcr.pl").unwrap(),
            "https://desk.itcr.pl"
        );
        assert!(normalize_server_url("   ").is_err());
    }

    #[test]
    fn test_is_peer_online() {
        let now = 1_797_292_000;
        assert!(is_peer_online(Some(now - 10), now));
        assert!(is_peer_online(Some(now - 90), now));
        assert!(!is_peer_online(Some(now - 91), now));
        assert!(!is_peer_online(Some(0), now));
        assert!(!is_peer_online(None, now));
    }

    #[test]
    fn test_deserialize_raw_peer_minimal() {
        let raw = r#"{"row_id":1,"id":"1556572649","hostname":"pc-1"}"#;
        let peer: RawPeer = serde_json::from_str(raw).unwrap();
        assert_eq!(peer.id, "1556572649");
        assert_eq!(peer.hostname, "pc-1");
        assert_eq!(peer.last_online_time, None);
    }

    #[test]
    fn test_deserialize_envelopes() {
        let login_json = r#"{"code":0,"data":{"token":"abc123"}}"#;
        let env: ApiEnvelope<LoginData> = serde_json::from_str(login_json).unwrap();
        assert_eq!(env.code, 0);
        assert_eq!(env.data.unwrap().token, "abc123");

        let null_list_json = r#"{"code":0,"data":{"list":null,"total":0}}"#;
        let paged_env: ApiEnvelope<PagedList<RawPeer>> =
            serde_json::from_str(null_list_json).unwrap();
        assert_eq!(paged_env.code, 0);
        let paged = paged_env.data.unwrap();
        assert!(paged.list.is_empty());
        assert_eq!(paged.total, 0);
    }

    #[test]
    fn test_create_address_book_path() {
        assert_eq!(
            create_address_book_path(true, 0),
            "/api/admin/my/address_book/create"
        );
        assert_eq!(
            create_address_book_path(false, 0),
            "/api/admin/my/address_book/create"
        );
        assert_eq!(
            create_address_book_path(true, 5),
            "/api/admin/address_book/create"
        );
        assert_eq!(
            create_address_book_path(false, 5),
            "/api/admin/my/address_book/create"
        );
    }
}
