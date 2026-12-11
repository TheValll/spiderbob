# spiderbob

**spiderbob is a project combining robotics and artificial intelligence.**

---

## Table of Contents / Sommaire

- [Goal of spiderbob](#goal-of-spiderbob)
- [Environment Setup](#environment-setup)
- [Commands](#commands)
- [Logbook](#logbook)

---

## Goal of spiderbob

- The main objective of spiderbob is to improve my skills in mobile robotics and AI following the [DeepSight-Nebula](https://github.com/TheValll/DeepSight-Nebula) project.

---

## Environment Setup

The project runs on **macOS (Apple Silicon)** with a native **ROS 2 Jazzy** and **Rust** for the kinematics.
The ROS 2 install must include the Rust message bindings (`rosidl_generator_rs`).

```zsh
brew install rust git-lfs
git lfs pull
source ~/ros2_env/env.zsh
cd app
colcon build --symlink-install
source install/setup.zsh
```

| Package | Content |
|---|---|
| `spiderbob_description` | URDF, meshes and RViz display |
| `spiderbob_kinematics` | Rust inverse kinematics, tripod gait and ROS 2 node |

With Nushell, the ROS environment is loaded at startup: use `ros-source` instead of `source install/setup.zsh`.

---

## Commands

```zsh
ros2 launch spiderbob_description display.launch.xml
ros2 launch spiderbob_kinematics gait.launch.xml
ros2 run teleop_twist_keyboard teleop_twist_keyboard --ros-args -p speed:=0.2 -p turn:=0.8
cd app/src/spiderbob_kinematics && cargo test --release
```

1. RViz with a slider for each joint.
2. RViz with the robot walking from `/cmd_vel`.
3. Drive with the keyboard, in a second terminal.
4. Run the kinematics tests.

---

## Logbook

In this section, I'll document my project, take notes, post results, and reflect on my work.

### 11/13/2026

I started by assessing the project's feasibility and budget. My current plan is an autonomous hexapod with three degrees of freedom per leg, 18 servomotors, a 3D camera, and a 360° LiDAR.

I found a used [Intel RealSense D435i](https://www.realsenseai.com/products/depth-camera-d435i/) on Leboncoin for €200, compared with an observed new price of €538.80.

#### LiDAR comparison

I compared multiple lidar; for my usage, the SLAMTEC RPLIDAR C1 has the best compromise.

| Manufacturer | Model       | Advertised maximum range | Price considered | Notes                                                                 | Official link                                                                        |
| ------------ | ----------- | ------------------------ | ---------------- | --------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| SLAMTEC      | RPLIDAR C1  | 12 m                     | €83.90           | IP54, ToF technology, documentation and ROS 2 driver                  | [RPLIDAR C1 specifications](https://www.slamtec.com/en/c1/spec)                      |
| YDLIDAR      | T-mini Plus | 12 m                     | ~€68–90          | Very compact; advertised resistance to ambient light up to 60,000 lux | [T-mini Plus](https://www.ydlidar.com/product/category/tof/ydlidar-t-mini-plus.html) |
| LDROBOT      | D500        | 12 m                     | ~€60–79          | Compact; 5,000 measurements/s; ROS/ROS 2 support                      | [LDROBOT sensors](https://www.ldrobot.com/sensors)                                   |

#### Servomotor comparison

Same for the servomotor, the dynamixel XL430-W250-T gets the best comparison and feedback on reddit and more stuff, I also found an offer on Leboncoin for 18 servomotors without cables at €320. So I'll buy them.

| Manufacturer | Model                  | Advertised stall torque | Price considered  | Notes                                                                | Link                                                                                   |
| ------------ | ---------------------- | ----------------------- | ----------------- | -------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| ROBOTIS      | Dynamixel XL430-W250-T | 1.5 N·m                 | €17.78 each, used | Official SDK, ROS 2 support; used on the Hexapod Make 2              | [ROBOTIS XL430-W250-T](https://en.robotis.com/shop_en/item.php?it_id=902-0135-000)     |
| Feetech      | STS3215-C018 (12 V)    | ~2.94 N·m               | €23.90 each, new  | Metal gears, encoder; used in LeRobot projects and personal hexapods | [GoTronic STS3215-C018](https://www.gotronic.fr/art-servo-serie-360-deg-12v-48041.htm) |
| Hiwonder     | HX-35H                 | ~3.43 N·m               | $18.99 each, new  | Used on the JetHexa; high advertised torque                          | [Hiwonder HX-35H](https://www.hiwonder.com/products/hx-35h)                            |

#### Power distribution and current limits

After a few hours of research, I found four possible ways to power the 18 servos. They are arranged in six branches of three servos each. A branch could draw up to 4.2 A at 12.2 V, while the connector on its first servo is rated for 3 A.

**Option 1: Use the existing power hub and splitters.** This assumes that, in practice, the three servos on each branch draw less than 3 A together. I have a 10 A power hub and two splitters rated for 3 A each. I could connect branches B1, B3, and B5 to one splitter, and B2, B4, and B6 to the other. This would require the branches sharing a splitter not to draw their peak current at the same time, and the total current through each splitter to remain below 3 A. I would also limit the servos' output to reduce current draw.

**Option 2: Buy a six-port power hub.** One possibility is the [Tribotix 6-port XH/XM/XL power hub](https://tribotix.com/product/6-port-xh-xm-xl-power-hub-3pin/), but it is consistently out of stock in Europe. I have contacted Tribotix to ask when it will be restocked and what current it supports.

**Option 3: Build a custom power hub.** A DIY hub with six TTL ports would cost about €15.

**Option 4: Wire the servos directly.** Connect the data lines to the USB interface and distribute power and ground separately, with 3 A protection on each branch. This would eliminate the power hub.

For initial testing, I will try option 1 and monitor current draw and temperature while waiting for Tribotix's reply. If the current limits become a problem, I will consider options 3 and 4.

### 11/14/2026

Today, I discovered the world of PCB design, so I decided to give option 3 a try. I spent some time learning [EasyEDA](https://easyeda.com/) and designed my own power distribution board with seven TTL ports and a planned capacity of 12 V / 20 A.

Here's what I came up with: the electrical schematic, the PCB layout, and a 3D render.

![Electrical schematic](schemas/schema1.png)
![PCB layout](schemas/schema2.png)
![3D render of the PCB](schemas/schema3.png)

Now I'm waiting for the PCB to arrive. I've decided to go with option 3 instead of option 1, using my own board in place of the [ROBOTIS U2D2 power hub](https://www.generationrobots.com/fr/403359-u2d2-power-hub-board.html).

I can now make a list of the hardware I'll need for the next steps:

1. Test the servos when they arrive and start developing on my desktop.
2. Work on the onboard system and mechanical parts over the next few months.

#### Hardware List

| Component                             | Reference                                                                                                                                                                                                                                                                                       |                       Price | Purchased? |
| ------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------: | ---------- |
| 18× Servomotors                       | [ROBOTIS Dynamixel XL430-W250-T](https://docs.robotis.com/docs/dxl/model_reference/x_series/xl_series/xl430-w250/)                                                                                                                                                                              |                     €320.00 | Yes        |
| 1× Seven-port distribution PCB        | Custom 12 V / 20 A PCB with XT60 and screw-terminal inputs.                                                                                                                                                                                                                                     |                      €73.35 | Yes        |
| 1× USB-to-TTL interface               | [ROBOTIS U2D2 — 902-0132-000](https://www.gotronic.fr/art-carte-de-programmation-u2d2-30363.htm)                                                                                                                                                                                                |                      €60.45 | Yes        |
| 15× X3P JST–JST cables, 100 mm        | [MYBOTSHOP — DYNAMIXEL Cable X3P 100mm](https://www.mybotshop.de/DYNAMIXEL-Cable-X3P-100mm)                                                                                                                                                                                                     |                      €44.62 | Yes        |
| 10× X3P JST–JST cables, 180 mm        | [MYBOTSHOP — DYNAMIXEL Cable X3P 180mm](https://www.mybotshop.de/?a=7380&lang=eng)                                                                                                                                                                                                              |                      €39.83 | Yes        |
| 5× X3P JST–JST cables, 300 mm         | [MYBOTSHOP — DYNAMIXEL Cable X3P 300mm](https://www.mybotshop.de/DYNAMIXEL-Cable-X3P-300mm_1)                                                                                                                                                                                                   |                      €30.00 | Yes        |
| 1× AC/DC power supply                 | [Weishuo — 12 V / 20 A / 240 W](https://www.amazon.fr/gp/product/B0GR7XFHKT/)                                                                                                                                                                                                                   |                         €33 | Yes        |
| 1× RGB-D camera                       | [Intel RealSense D435i](https://www.realsenseai.com/products/depth-camera-d435i/)                                                                                                                                                                                                               |                     €214.19 | Yes        |
| 1× LiDAR, USB adapter                 | [SLAMTEC RPLIDAR C1 — GoTronic 38763](https://www.gotronic.fr/art-capteur-de-distance-rplidar-c1-38898.htm)                                                                                                                                                                                     |                      €83.90 | Yes         |
| 18× Idler sets                        | [ROBOTIS HN11-I101 — MyBotShop](https://www.mybotshop.de/DYNAMIXEL-XL430-HN11-I101-Set_1)                                                                                                                                                                                                       |                     €125.10 | Yes        |
| Screws and nuts (see the table below) | vis-express.fr and Amazon — [Screws and nuts](#screws-and-nuts)                                                                                                                                                                                                                                 |                      €57.72 | Yes        |
| 1× 3D printer                         | [Bambu Lab P2S Combo (with AMS 2 Pro)](https://eu.store.bambulab.com/products/p2s)                                                                                                                                                                                                              |                     €599.00 | Yes        |
| Filament                              | Bambu Lab: 2 kg [PETG-CF](https://eu.store.bambulab.com/products/petg-cf), 2 kg [PETG Matte](https://eu.store.bambulab.com/collections/petg), 1 kg [TPU 95A HF](https://eu.store.bambulab.com/products/tpu-95a-hf), 1 kg [PLA Basic](https://eu.store.bambulab.com/products/pla-basic-filament) |                     €114.06 | Yes        |
| 3× USB-C data cables, 10 Gbps         | [UGREEN USB-C to USB-C, 240 W](https://www.amazon.fr/dp/B0GZMCN439) — 1 m for the camera, 2 m for the U2D2 and the LiDAR.                                                                                                                                                                       |                      €33.47 | Yes        |
| 1× Onboard computer                   | [NVIDIA Jetson Orin Nano Super Developer Kit, 8 GB](https://fr.rs-online.com/web/p/modules-de-developpement-pour-processeurs/2647384), new or used.                                                                                                                                             |                   ~€450–500 | No         |
| 1× NVMe SSD                           | M.2 2280, 256–512 GB, for Ubuntu and ROS 2.                                                                                                                                                                                                                                                     |                     ~€30–40 | No         |
| 1× Battery                            | Custom 10.8 V NiMH pack from La Boîte à Piles, 9 Panasonic Sub-C cells, ≤ 210 × 48 × 25 mm, XT60.                                                                                                                                                                                               |                        ~€75 | No         |
| 1× Battery charger                    | [Gens Ace iMars S100](https://www.amazon.fr/GensAce-Balance-Chargeur-connecteur-batteries/dp/B0DKSC3ZKJ) — 100 W, NiMH and lithium, XT60.                                                                                                                                                       |                        ~€58 | No         |
| 1× Main fuse and holder               | [PNGKNYOCN XT60 extension with blade-fuse holder](https://www.amazon.fr/PNGKNYOCN-dextension-batterie-dalimentation-portable/dp/B0CGQZ1L4F) — 15 A fuse right after the battery.                                                                                                                |                         ~€9 | Yes        |
| 1× XT60 Y splitter                    | [XT60 Y, 1 male to 2 female, ×2](https://www.amazon.fr/connecteurs-parall%C3%A8les-extension-r%C3%A9partiteur-multirotors/dp/B0BL6XLKCK) — splits the servo and computer branches.                                                                                                              |                        ~€13 | Yes        |
| 1× Servo power switch                 | [OTOTEC XT60 toggle switch, 15 A](https://www.amazon.fr/Interrupteur-%C3%A9lectrique-avec-connecteur-XT60/dp/B0C7CB3H13) — cuts the servos only, as an emergency stop.                                                                                                                          |                        ~€15 | Yes        |
| 1× Computer fuse and holder           | Inline fuse holder with a 5 A fuse on the computer branch.                                                                                                                                                                                                                                      |                         ~€5 | No         |
| 1× Computer power switch              | Inline switch, ≥ 5 A, on the computer branch.                                                                                                                                                                                                                                                   |                         ~€5 | No         |
| 1× Step-up converter                  | [DFRobot DFR0946 buck-boost — Gotronic](https://www.gotronic.fr/art-regulateur-1-a-33-vcc-dfr0946-35165.htm) — set to 19 V for the Jetson, screw terminals.                                                                                                                                     |                      €10.70 | Yes         |
| 1× Jetson power cable                 | 5.5 × 2.5 mm male barrel plug with screw terminal, on the converter output.                                                                                                                                                                                                                     |                         ~€5 | No         |
| **PROVISIONAL TOTAL**                 | **Excluding shipping**                                                                                                                                                                                                                                                                          | **~€2,504–2,564 estimated** |            |

#### Dimensions and 3D Models

| Component                      | Dimensions (W × H × D)            | Weight      | 3D files                                                                 |
| ------------------------------ | --------------------------------- | ----------- | ------------------------------------------------------------------------ |
| ROBOTIS Dynamixel XL430-W250-T | 28.5 × 46.5 × 34 mm               | 57.2 g each | [STEP](modelisations/components/ROBOTIS_XL430-W250-T.stp)                |
| Seven-port distribution PCB    | 62.6 × 60 × 23 mm with components | —           | [STEP](modelisations/components/Custom_7-port-distribution-PCB.step)     |
| ROBOTIS U2D2                   | 48 × 18 × 14.9 mm                 | 9 g         | [STEP (USB-C revision)](modelisations/components/ROBOTIS_U2D2.stp)       |
| Intel RealSense D435i          | 90 × 25 × 25 mm                   | 72g         | [DAE](modelisations/components/Intel_RealSense-D435i.dae)                |
| SLAMTEC RPLIDAR C1             | 55.6 × 55.6 × 41.3 mm             | 110 g       | [STEP (dev kit)](modelisations/components/SLAMTEC_RPLIDAR-C1_devkit.stp) |

#### Servo bus ports

| PCB port | Connected to | Servo IDs (coxa, femur, tibia) |  Cable |
| -------- | ------------ | ------------------------------ | -----: |
| CN1      | U2D2 (TTL)   | —                              | 100 mm |
| CN2      | Rear right   | 10, 11, 12                     | 180 mm |
| CN3      | Middle right | 13, 14, 15                     | 180 mm |
| CN4      | Front right  | 16, 17, 18                     | 300 mm |
| CN5      | Front left   | 1, 2, 3                        | 300 mm |
| CN6      | Middle left  | 4, 5, 6                        | 180 mm |
| CN7      | Rear left    | 7, 8, 9                        | 180 mm |

### 11/15/2026

#### Electrical and project diagrams

Today, I took some time to draw the electrical schematic and an overview of the whole project.

![System overview: servo IDs, power distribution board and wiring](schemas/schema4.png)

#### 3D hexapod prototype

After a few Google searches, I found 3D models of all the components I need for development. Having those models helped me a lot when I started building the hexapod in 3D.

I used [Fusion 360](https://fusion-360.fr/) to build a first hexapod prototype with AI and see what Claude Opus 5.5 could do through MCP. With the 3D models as context, Claude came up with a first look that was exactly what I wanted: cool without looking scary.

![First hexapod prototype](schemas/schema5.gif)

#### Provisional materials

With this 3D prototype, I have 10 unique parts to print. The goal of this step is to research which material I'll use to print each of them.

| Part          | Quantity | Material |
| ------------- | -------: | -------- |
| Bottom plate  |        1 | PETG     |
| Mid plate     |        1 | PETG     |
| LiDAR bridge  |        1 | PETG     |
| Camera base   |        1 | PETG     |
| Camera cradle |        1 | PETG     |
| Standoff      |        8 | PETG     |
| Coxa bracket  |        6 | PETG-CF  |
| Femur bracket |        6 | PETG-CF  |
| Tibia         |        6 | PETG-CF  |
| Foot          |        6 | TPU 95A  |

Test samples for the first print order, with one complete leg (STL in `modelisations/hexapode/samples`):

| Sample         | Material | Checks                                                                       |
| -------------- | -------- | ---------------------------------------------------------------------------- |
| Coxa rail      | PETG     | Servo fit between the rails, case screws, coxa arm clearance                 |
| Nut traps      | PETG     | M3 nut in hex traps of 5.6, 5.7 and 5.8 mm (1, 2 and 3 marks): keep the best |
| LiDAR template | PETG     | LiDAR pocket and its 4 holes on the 43 × 43 mm square                        |

#### Screws and nuts

| Type | Quantity | Reference | Price |
| --- | ---: | --- | ---: |
| M2 × 6 socket head, ISO 4762 (horns and idlers) | 144 | [vis-express, A2, ×200](https://www.vis-express.fr/vis-metaux-chc-btr-filetage-total-inox-a2-din-912-iso-4762/36711-2598830-vis-metaux-inox-a2-chc-btr-cle-de-15-hc15-filetage-total-m2x6.html) | €5.76 |
| M2.6 × 6 self-tapping for plastic, domed head, Torx T8 (servo cases) | 72 | [Amazon, qxayxa 520-piece kit (70 × M2.6 × 6), 2 kits](https://www.amazon.fr/dp/B0CJJJC131) | €16.98 |
| M2.5 × 6 socket head (LiDAR) | 4 | [vis-express, A2, ×10](https://www.vis-express.fr/vis-metaux-chc-btr-filetage-total-inox-a2-din-912-iso-4762/36720-2599636-vis-metaux-inox-a2-chc-btr-cle-de-2-hc2-m25x6-filetage-total.html) | €4.44 |
| M3 × 6 | 2 | [vis-express, A2, ×10](https://www.vis-express.fr/vis-metaux-chc-btr-filetage-total-inox-a2-din-912-iso-4762/36726-2595617-vis-metaux-inox-a2-chc-btr-cle-de-25-hc25-m3x6-filetage-total.html) | €4.44 |
| M3 × 10 | 2 | [vis-express, A2, ×10](https://www.vis-express.fr/vis-metaux-chc-btr-filetage-total-inox-a2-din-912-iso-4762/36730-2597692-vis-metaux-inox-a2-chc-btr-cle-de-25-hc25-m3x10-filetage-total.html) | €4.44 |
| M3 × 12 | 4 | [vis-express, A2, ×10](https://www.vis-express.fr/vis-metaux-chc-btr-filetage-total-inox-a2-din-912-iso-4762/36731-2616466-vis-metaux-inox-a2-chc-btr-cle-de-25-hc25-m3x12-filetage-total.html) | €4.44 |
| M3 × 16 | 2 | [vis-express, A2, ×10](https://www.vis-express.fr/vis-metaux-chc-btr-filetage-total-inox-a2-din-912-iso-4762/19604-2603864-vis-metaux-inox-a2-chc-btr-cle-de-25-hc25-m3x16-filetage-total.html) | €4.44 |
| M3 × 45 | 8 | [vis-express, A4, ×10](https://www.vis-express.fr/vis-metaux-chc-btr-filetage-total-inox-a4-din-912-iso-4762/56531-2541662-vis-metaux-chc-btr-m3x45-filetee-sur-17-cle-de-25-hc25-inox-a4.html) | €10.14 |
| M3 hex nut, DIN 934 (LiDAR bridge, camera base) | 6 | [vis-express, A2, ×30](https://www.vis-express.fr/ecrou-hexagonal-hu-din-934-iso-4032-inox-a2/36813-2517464-ecrou-hexagonal-hu-m3-inox-a2-wax-lubrifie.html) | €1.44 |
| M3 nylon-insert nut, DIN 985 (8 standoffs, camera pivot) | 10 | [vis-express, zinc-plated, ×10](https://www.vis-express.fr/ecrou-frein-din-985-din-985vs4325/31289-2446328-ecrou-frein-m3-acier-zingue.html) | €1.20 |
| **Total, excluding shipping** |  |  | **€57.72** |

#### Adjustable camera mount

| Notch | Angle (down) | Radians |
| ----: | -----------: | ------: |
|     1 |        0 deg |   0.000 |
|     2 |       10 deg |   0.175 |
|     3 |       20 deg |   0.349 |
|     4 |       30 deg |   0.524 |

#### Provisional limits

Top view, coxa limits (+ = counter-clockwise seen from above):

```
                               FRONT
  FL  C: -58/+58 deg                     FR  C: -58/+58 deg
         -1.012/+1.012 rad                      -1.012/+1.012 rad
                [C]                              [C]
                   \                            /
                    +--------------------------+
                    |                          |
 ML [C]-------------|        SPIDERBOB         |-------------[C] MR
 C: -58/+58 deg     |        (top view)        |  C: -58/+58 deg
 -1.012/+1.012 rad  |                          |  -1.012/+1.012 rad
                    +--------------------------+
                   /                            \
                [C]                              [C]
  BL  C: -58/+58 deg                     BR  C: -58/+58 deg
         -1.012/+1.012 rad                      -1.012/+1.012 rad
                               REAR
```

Side view of one leg, femur and tibia limits (same for all six legs):

```
              F: -83 deg (-1.449 rad) up / +78 deg (+1.361 rad) down
                          |
  BODY ===[C]============[F]============[T]
                                          \
                                           \    T: -160 deg (-2.793 rad) unfold
                                            \       +32 deg (+0.559 rad) fold
                                             \
                                              O  foot
```

#### Estimated mass

| Item                                                                                                             | Mass                   |
| ---------------------------------------------------------------------------------------------------------------- | ---------------------- |
| Printed parts (from the model volumes, 20–40 % infill; the plates, shell and brackets are thin, so almost solid) | ~0.8 kg (0.76–0.92 kg) |
| 18× Dynamixel XL430 servos                                                                                       | 1.03 kg                |
| Camera, LiDAR, U2D2, PCB, cables and screws                                                                      | ~0.36 kg               |
| **Current subtotal**                                                                                             | **~2.2 kg**            |
| Battery (3S 5000 mAh) and onboard computer added                                                                 | **~2.7–3.0 kg**        |

#### Estimated servo torque

| Movement              | Max femur torque | % of the 85 % limit | Max current per leg |
| --------------------- | ---------------: | ------------------: | ------------------: |
| Standing              |         0.29 N·m |                23 % |              0.48 A |
| Tripod walk           |         0.75 N·m |                59 % |              0.95 A |
| Ripple walk           |         0.52 N·m |                41 % |              0.72 A |
| Turn in place         |         0.74 N·m |                58 % |              0.94 A |
| Climbing a 50 mm step |         0.56 N·m |                44 % |              1.03 A |
| Getting up from lying |         0.50 N·m |                39 % |              1.01 A |

#### Standing pose

| Joint  |       Angle | Radians |
| ------ | ----------: | ------: |
| Coxa   |       0 deg |   0.000 |
| Femur  |     −23 deg |  −0.401 |
| Tibia  |    +110 deg |  +1.920 |
| Camera | 10 deg down |   0.175 |


### 11/22/2026

After a few days, I've done a lot of things. I tried to find a way to get my 3D parts printed, but I didn't have any contacts for that and some places never answered, so I decided to buy my own printer and print my parts myself. That decision makes the project budget a lot higher, but most of the manufacturers quoted me around €1,300 for production. So I'm going to gain more experience in 3D printing by myself, and that will be very useful for other personal projects in the future. And I've wanted one for a long time.

I also started to lay some foundations for the onboard system. I think I'll go with the best value option, the Jetson Orin Nano Super 8 GB, with a single battery split into two branches: one for the 18 servos and one, through a 19 V regulator, for the onboard computer.

The project diagram should look like this:

![Planned onboard setup: Jetson Orin Nano Super, battery split into a servo branch and a computer branch](schemas/schema6.png)

At the end of the day, I reshaped the robot prototype in Fusion with Claude Opus 5.5 to improve its weight and space, with the assumed onboard components:
- Jetson Orin Nano Super 8 GB
- Battery
- DFRobot DFR0946 step-up converter

I removed the top cover to save weight and improve accessibility:

![Prototype v2: open frame without the cover, LiDAR table, Jetson, battery and step-up converter](schemas/schema7.gif)

#### New mass and torque estimation

| Item | Mass |
| --- | ---: |
| Body: printed frame (plates, standoffs, LiDAR table, camera base), 6 coxa servos, PCB, U2D2, LiDAR, screws | 0.94 kg |
| Jetson Orin Nano Super 8 GB developer kit (bare) | 0.17 kg |
| Battery: custom 9 × Sub-C NiMH pack, 10.8 V ~3000 mAh (estimate, the Matrix 5000 mAh was 0.77 kg) | ~0.55 kg |
| Step-up converter: DFRobot DFR0946 (distributor weight) | 0.07 kg |
| 6 legs: 12 servos, brackets, tibias with the print sole, TPU feet | 1.21 kg |
| Camera and cradle | 0.09 kg |
| **Model total** | **3.03 kg** |
| Servo cables, XT60 power wiring, fuses and switches (estimate) | ~0.1 kg |
| **Estimated total** | **~3.1 kg** |

| Movement              | Max femur torque | % of the 85 % limit | Max current per leg |
| --------------------- | ---------------: | ------------------: | ------------------: |
| Standing              |         0.30 N·m |                24 % |              0.50 A |
| Tripod walk           |         0.78 N·m |                62 % |              0.99 A |
| Ripple walk           |         0.54 N·m |                43 % |              0.74 A |
| Turn in place         |         0.77 N·m |                61 % |              0.98 A |
| Climbing a 50 mm step |         0.58 N·m |                46 % |              1.06 A |
| Getting up from lying |         0.52 N·m |                41 % |              1.04 A |

### 12/01/2026

This week, I contacted several battery companies to have a custom pack made; I'll go for a NiMH or a lithium solution.
For the onboard computer, I'll look for a used Jetson Orin Nano Super 8 GB on Leboncoin or other websites, with a step-up converter.

I finished printing all my parts. I need to wait for the 9 remaining Dynamixel servos to build the whole robot.

I also need to rebuild my bottom plate for the battery, which is not decided yet.

The power supply I bought was really bad: its voltage was too high and I broke 1 of my 5 PCBs because of it.

I'm still waiting for my Dynamixel cables from MYBOTSHOP, not shipped yet.

The next steps are to keep learning electronics with my courses, and SLAM with a certification.

### 12/11/2026

I got my Udemy SLAM certification: [ROS 2 Nav2 with SLAM and Navigation](https://www.udemy.com/certificate/UC-766143d5-5139-484d-b022-52f512f77194/).

For the battery, I decided to go with NiMH: it's safer and more reliable for this project. La Boîte à Piles will build a custom 10.8 V pack with Panasonic Sub-C cells, and I'm waiting for their quote. I'm also still waiting for my 100 mm TTL cables.

The 9 remaining servos arrived, so I assembled the whole robot. It stands on its own, even without power:

![SpiderBob assembled, legs stretched out](schemas/schema8.jpg)
![SpiderBob standing, front view](schemas/schema9.jpg)
![SpiderBob standing, three-quarter view](schemas/schema10.jpg)
![SpiderBob from above, with the PCB in the middle](schemas/schema11.jpg)
![SpiderBob from the back, PCB and XT60 input](schemas/schema12.jpg)

While waiting for the cables and the battery, I coded the kinematics in Rust. For each leg, the code finds the 3 servo angles that put the foot where I want it. The legs walk in two groups of three, and each foot stays in its own zone so the legs never touch. I can already drive the robot with my keyboard in RViz.

![SpiderBob tripod gait: forward, backward, strafe, diagonals and turns at different speeds](schemas/schema13.gif)
