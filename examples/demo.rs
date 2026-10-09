fn main() {
    let mut w = immunocybchain::ReplayWindow::new(1024).unwrap();
    println!(
        "first={}, replay={}",
        w.claim("signed-message-1", "peer").unwrap(),
        w.claim("signed-message-1", "peer").unwrap()
    );
}
