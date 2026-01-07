#![allow(unused)]
use std::net::SocketAddr;

use axum::{Router, response::Html, routing::get, serve::Listener};
use tokio::{
    io::AsyncReadExt, net::{TcpListener, TcpStream}
};


#[tokio::main]
async fn main() {
    let router = Router::new().route(
        "/hello", 
get(|| async {Html("<p>hello world</p>")}),
    );
    let addr = SocketAddr::from(([127,0,0,1], 8080));
    let listner = TcpListener::bind(addr).await.unwrap();
    println!("Server is listining {:?}", listner);
    axum::serve(listner,router)
    .await
    .unwrap();    
}

async fn handle_res(stream: &mut TcpStream) -> String {
    let mut buffer = [0; 1024];
    stream.read(&mut buffer).await.expect("error reading stream data");
    let request = String::from_utf8_lossy(&buffer[..]).to_string();
    return request;
}