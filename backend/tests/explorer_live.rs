//! Explicit, read-only smoke test; requires redis-server and public network access.
use qbitcoin_api::{cache, explorer::Explorer, providers::Providers};
use std::{
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::Duration,
};

struct RedisProcess {
    process: Child,
    directory: PathBuf,
}
impl Drop for RedisProcess {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}
#[tokio::test]
#[ignore = "Requires redis-server and public network; run explicitly with --ignored"]
async fn live_dashboard_market_cache_and_op_return() {
    let directory =
        std::env::temp_dir().join(format!("qbitcoin-explorer-live-{}", std::process::id()));
    std::fs::create_dir(&directory).unwrap();
    let socket = directory.join("redis.sock");
    let process = Command::new("redis-server")
        .args([
            "--port",
            "0",
            "--save",
            "",
            "--appendonly",
            "no",
            "--unixsocket",
        ])
        .arg(&socket)
        .args(["--unixsocketperm", "700"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let _redis = RedisProcess { process, directory };
    for _ in 0..100 {
        if socket.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let connection = cache::connect(&format!("redis+unix://{}", socket.display()))
        .await
        .unwrap();
    let explorer = Explorer::new(Providers::new(None).unwrap(), connection.clone());
    let (network, market) = tokio::join!(explorer.overview(), explorer.market());
    let overview = network.unwrap();
    let market = serde_json::to_value(market.unwrap()).unwrap();
    assert_eq!(
        overview.blocks.len(),
        10,
        "Live overview has all ten recent blocks"
    );
    let recent = overview.recent_transactions.as_ref().unwrap();
    assert_eq!(recent.data.height, overview.chain.data.height);
    assert_eq!(recent.data.txids.len(), 10);
    assert!(overview.adjustment.is_some());
    assert_eq!(market["quote"]["source"], "coinmarketcap");
    assert_eq!(market["chart"]["source"], "kraken");
    assert!(
        market["chart"]["data"]
            .as_array()
            .is_some_and(|points| (24..=25).contains(&points.len()))
    );
    let cached = serde_json::to_value(explorer.market().await.unwrap()).unwrap();
    assert_eq!(
        cached, market,
        "Second market request reuses both cached snapshots"
    );
    let mut redis = connection;
    for (key, maximum) in [
        ("market:quote", 60),
        ("market:chart", 300),
        ("overview:dashboard", 15),
    ] {
        let ttl: i64 = redis::cmd("TTL")
            .arg(format!("qb:explorer:v1:mainnet:{key}"))
            .query_async(&mut redis)
            .await
            .unwrap();
        assert!(ttl > 0 && ttl <= maximum, "{key} has the documented TTL");
    }
    let tx = explorer
        .transaction(&recent.data.txids[0], 0, 0, Some(&recent.data.block_hash))
        .await
        .unwrap();
    // Modern coinbase witness commitments are public binary OP_RETURN outputs.
    let data = tx
        .data
        .transaction
        .outputs
        .iter()
        .find_map(|output| output.op_return.as_ref())
        .unwrap();
    assert!(data.script_hex.starts_with("6a"));
    assert!(!data.data_hex.is_empty());
    assert!(data.decode_error.is_none());
    println!(
        "Verified live height {}, ten block/transaction rows, both price feeds, cache TTLs and coinbase OP_RETURN.",
        overview.chain.data.height
    );
}
