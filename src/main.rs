use wgpu::Instance;

#[tokio::main]
async fn main() {
    let instance = Instance::default();

    for adapter in instance.enumerate_adapters(wgpu::Backends::all()).await {
        let info = adapter.get_info();
        println!("Found GPU: {:?}", info);
    }
}
