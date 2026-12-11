# eden-switch-emulator

Lightweight **Go** container metadata inspector and **Vulkan / Turnip** configuration toolkit for **Eden Switch**—organizing `NSP`, `XCI`, `NSZ`, and `XCZ` library entries, asynchronous SPIR-V shader caches, **Adreno Turnip** mobile driver overrides, and **Steam Deck** docked/handheld controller profiles.

<p align="center">
<img width="192" height="192" alt="images1" src="https://github.com/user-attachments/assets/0cdd1b0c-02c6-446c-9aa8-fd33a7be0a04" />
<img width="640" height="360" alt="images2" src="https://github.com/user-attachments/assets/ee672fec-f136-4ad8-a273-2d1ffc9143aa" />


## Container Validator & Vulkan Async Shader Profiles (Go)

- **Format Classifier (`internal/nsp/container.go`)** — parses title container extensions (`NSP`, `XCI`, `NSZ`, `XCZ`), validates docked vs handheld resolution multipliers (`1x`, `2x`, `3x`), and checks shader-cache alignment.
- **Turnip & Steam Deck Config (`configs/eden_turnip.json`)** — manages `Mesa Turnip` Vulkan extensions, ASTC decoding modes, and 60fps pacing toggles.

<img width="1440" height="1173" alt="images3" src="https://github.com/user-attachments/assets/9e12e67b-ffcb-4f9f-ad9c-c6187a8e7898" />

```bash
go run ./cmd/eden-profile -format nsz -scale 2 -deck
```

<p align="center">
<img width="640" height="312" alt="images4" src="https://github.com/user-attachments/assets/e12514d4-70dd-41f5-ae7f-414d4ce92eb4" />
<img width="920" height="430" alt="images5" src="https://github.com/user-attachments/assets/8d7fdd63-a138-4a54-b3e7-6899fa1e26bf" />


## Multi-Platform Rendering & Library Previews

Hardware-aware defaults separate desktop Vulkan pipelines from handheld Adreno Turnip driver overrides so shader compilation stalls remain minimal across both desktop and portable setups.

<p align="center">
<img width="1464" height="872" alt="images6" src="https://github.com/user-attachments/assets/f69f3eef-79b6-4cd4-8e42-46c926b5d517" />

<img width="739" height="415" alt="images7" src="https://github.com/user-attachments/assets/878bdab3-9c70-41e9-9163-5e1085e2c2bb" />
<img width="739" height="415" alt="images8" src="https://github.com/user-attachments/assets/4087bb8d-5673-410d-bbeb-7e7a7526549c" />
