use tokio::net::TcpListener;
use tokio::io::AsyncReadExt; // Data parhne ke tools

#[tokio::main]
async fn main() {
    
    let receptionist = TcpListener::bind("127.0.0.1:8080").await.unwrap();
    
    println!("Server: Main Port 8080 par start ho gaya hoon. Mehmaanon ka intezar hai...");

    
    loop {
        
        
        let (mut client_socket, client_address) = receptionist.accept().await.unwrap();
        
        println!("Server: Naya mehmaan aaya hai! Address: {}", client_address);

        
        tokio::spawn(async move {
            
            
            let mut buffer = [0; 1024]; 

            // 5. Mehmaan se data parhna (Read)
            // .await lagaya taa ke agar mehmaan slow type kar raha hai, to task pause ho jaye
            match client_socket.read(&mut buffer).await {
                Ok(bytes_read) => {
                    if bytes_read == 0 {
                        println!("Mazdoor: Mehmaan ({}) bina kuch bole chala gaya.", client_address);
                        return;
                    }

                    // Data ko text mein convert karke print kiya
                    let message = String::from_utf8_lossy(&buffer[..bytes_read]);
                    println!("Mazdoor: Mehmaan ({}) ne kaha:\n{}", client_address, message);
                }
                Err(e) => {
                    println!("Mazdoor: Mehmaan ({}) se baat karne mein error aaya: {}", client_address, e);
                }
            }
            
            // Task yahan khatam hoga aur socket khud ba khud band ho jayega
        });
        
        // Receptionist loop ke shuru mein wapas chala jayega (Agle mehmaan ke liye)
    }
}