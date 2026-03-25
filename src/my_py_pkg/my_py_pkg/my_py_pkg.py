#!/usr/bin/env python3
import rclpy
from rclpy.node import Node
from std_msgs.msg import String


class TestNode(Node):

    def __init__(self):
        super().__init__("test_py_node")
        self.counter_ = 0

        self.publisher_ = self.create_publisher(String, "/test_py_topic2", 10)

        self.subscription1_ = self.create_subscription(
            String,
            "/test_py_topic",
            self.topic_callback,
            10
        )

        self.subscription2_ = self.create_subscription(
            String,
            "/test_py_topic2",
            self.topic2_callback,
            10
        )

    def topic_callback(self, msg: String):
        if self.counter_ % 2 == 0:
            new_msg = String()
            new_msg.data = f"({self.counter_}): new msg: {msg.data}"
            self.publisher_.publish(new_msg)
        self.counter_ += 1

    def topic2_callback(self, msg: String):
        self.get_logger().info(f"test_py_topic2: new msg: {msg.data}")


def main(args=None):
    rclpy.init(args=args)
    node = TestNode()
    rclpy.spin(node)
    rclpy.shutdown()


if __name__ == "__main__":
    main()
