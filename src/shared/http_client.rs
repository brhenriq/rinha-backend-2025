use once_cell::sync::OnceCell;
use reqwest::{Client, ClientBuilder};
use std::time::Duration;

static HTTP_CLIENT: OnceCell<Client> = OnceCell::new();

pub fn get_http_client() -> &'static Client {
    HTTP_CLIENT.get_or_init(|| {
        ClientBuilder::new()
            .pool_max_idle_per_host(100)
            .connect_timeout(Duration::from_secs(5))
            .user_agent("backend/1.0")
            .build()
            .expect("ERROR ON CREATE HTTP CLIENT")
    })
}
