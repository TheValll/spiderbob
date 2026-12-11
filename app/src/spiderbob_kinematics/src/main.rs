use rclrs::*;
use ros_env::geometry_msgs::msg::Twist;
use ros_env::sensor_msgs::msg::JointState;
use ros_env::std_msgs::msg::Header;
use spiderbob_kinematics::{joint_angles, joint_names, Gait};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const DT: f64 = 0.02;

fn main() -> Result<(), RclrsError> {
    let mut executor = Context::default_from_env()?.create_basic_executor();
    let node = executor.create_node("spiderbob_gait")?;

    let cmd = Arc::new(Mutex::new([0.0; 3]));
    let cmd_in = Arc::clone(&cmd);
    let _sub = node.create_subscription("cmd_vel", move |msg: Twist| {
        *cmd_in.lock().unwrap() = [msg.linear.x, msg.linear.y, msg.angular.z];
    })?;

    let publisher = node.create_publisher::<JointState>("joint_states")?;
    let clock = node.get_clock();
    let names = joint_names();
    let mut gait = Gait::new();
    let mut angles = joint_angles(&gait.feet(0.0, 0.0, 0.0, 0.0)).unwrap();

    let _timer = node.create_timer_repeating(Duration::from_secs_f64(DT), move || {
        let [vx, vy, wz] = *cmd.lock().unwrap();
        if let Some(q) = joint_angles(&gait.feet(DT, vx, vy, wz)) {
            angles = q;
        }
        let msg = JointState {
            header: Header {
                stamp: clock.now().to_ros_msg().unwrap_or_default(),
                frame_id: String::new(),
            },
            name: names.clone(),
            position: angles.clone(),
            ..Default::default()
        };
        let _ = publisher.publish(msg);
    })?;

    executor.spin(SpinOptions::default()).first_error()
}
