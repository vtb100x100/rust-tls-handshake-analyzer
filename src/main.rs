use pcap::Capture;

fn main() {
    let filename = std::env::args().nth(1).expect("usage: tls-handshake-analyzer <file.pcap>");
    let mut cap = Capture::from_file(filename).expect("failed to open pcap");
    while let Ok(packet) = cap.next() {
        let data = packet.data;
        if data.len() > 5 && data[0] == 0x16 && data[1] == 0x03 {
            println!("TLS Handshake record detected: {} bytes", data.len());
        }
    }
}
