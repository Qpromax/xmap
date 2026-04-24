use clap::Parser;
use std::{io, mem, sync::Arc};
use tokio::{
    net::TcpStream,
    sync::Semaphore,
    time::{Duration, error::Elapsed, timeout},
};

#[derive(Parser)]
#[command(author, version, about = "xmap, an asynchronous ip:port scanner")]
struct Xmap {
    #[arg(default_value = "127.0.0.1")]
    ip: String,
    #[arg(default_value = "1-1024")]
    port: String,
    #[arg(short = 'f', long)]
    full: bool,
}

fn res_handle<T>(res: Result<io::Result<T>, Elapsed>, ip: impl AsRef<str>, port: u16) {
    match res {
        Ok(Ok(_)) => {
            println!("{}:{}", ip.as_ref(), port)
        }
        Ok(Err(_e)) => {
            // println!("{}:{} {e}", self.ip, port)
        }
        Err(_e) => {
            // println!("{}:{} {e}", self.ip, port)
        }
    }
}

async fn ping(ip: impl AsRef<str>, port: u16) {
    let res = timeout(
        Duration::from_secs(1),
        TcpStream::connect((ip.as_ref(), port)),
    )
    .await;
    res_handle(res, ip.as_ref(), port);
}

async fn ping_range(ip: impl AsRef<str>, begin: u16, end: u16) {
    let ip_share = Arc::new(ip.as_ref().to_string());
    let semaphore = Arc::new(Semaphore::new(1000));
    let mut handles = vec![];

    for i in begin..=end {
        let ip_clone = Arc::clone(&ip_share);
        let permit = semaphore.clone().acquire_owned().await.unwrap();
        let handle = tokio::spawn(async move {
            let _permit = permit;
            ping(ip_clone.as_str(), i).await;
        });
        handles.push(handle);
    }

    for handle in handles {
        let _ = handle.await;
    }
}

async fn ping_all(ip: impl AsRef<str>) {
    ping_range(ip.as_ref(), 1, 65535).await;
}

fn ports_split(ip: String) -> Result<(u16, u16), String> {
    if let Some((begin_str, end_str)) = ip.split_once('-') {
        let mut begin = begin_str.parse::<u16>().unwrap_or(1);
        let mut end = end_str.parse::<u16>().unwrap_or(1024);
        if begin > end {
            mem::swap(&mut begin, &mut end)
        }
        Ok((begin, end))
    } else {
        Err("Invalid form, reference '1-1000'".to_string())
    }
}

#[tokio::main]
async fn main() {
    let args = Xmap::parse();
    print!("Scanning: {} ", args.ip);
    match (args.full, args.port.find('-')) {
        (true, _) => {
            println!("1-65535...");
            ping_all(args.ip).await
        }
        (false, Some(_)) => {
            let (begin, end) = ports_split(args.port).expect("Invalid port range");
            println!("{}-{}...", begin, end);
            ping_range(args.ip, begin, end).await;
        }
        (false, None) => {
            let port = args.port.parse::<u16>().expect("Not a number");
            println!("{}...", port);
            ping(args.ip, port).await;
        }
    }
    println!("Done!");
}
