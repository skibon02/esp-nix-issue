fn main() {
    esp_idf_svc::sys::link_patches();
    loop {
        thread::sleep(Duration::from_secs(1));
    }
}
