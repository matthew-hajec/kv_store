mod server;
mod kv_store;

fn main() {
    let cfg =  server::Config {
        listen_addr: "127.0.0.1".to_string(),
        listen_port: 8080,
    };

    let server = server::build(cfg); 

    //println!("{}", cfg.listen_addr);

    server.start()
        .expect("Failed to start server");


    println!("Hello, world!");
}
