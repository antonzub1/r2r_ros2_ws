use color_eyre::Result;
use r2r::QosProfile;
use tokio_stream::StreamExt;

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;

    let ctx = r2r::Context::create()?;
    let mut node = r2r::Node::create(ctx, "test_r2r_node", "")?;
    let publisher =
        node.create_publisher::<r2r::std_msgs::msg::String>("/r2r_topic2", QosProfile::default())?;

    let mut sub1 =
        node.subscribe::<r2r::std_msgs::msg::String>("/r2r_topic", QosProfile::default())?;
    tokio::task::spawn(async move {
        let mut x: i32 = 0;
        loop {
            if let Some(msg) = sub1.next().await {
                if x % 2 == 0 {
                    publisher
                        .publish(&r2r::std_msgs::msg::String {
                            data: format!("({}): new msg: {}", x, msg.data),
                        })
                        .unwrap();
                }
            } else {
                break;
            }
            x += 1;
        }
    });

    let mut sub2 =
        node.subscribe_untyped("/r2r_topic2", "std_msgs/msg/String", QosProfile::default())?;
    tokio::task::spawn(async move {
        while let Some(msg) = sub2.next().await {
            println!("topic2: new msg: {}", msg.expect("Deserialization error"));
        }
    });

    let handle = tokio::task::spawn_blocking(move || {
        loop {
            node.spin_once(std::time::Duration::from_millis(100));
        }
    });

    handle.await?;

    Ok(())
}
